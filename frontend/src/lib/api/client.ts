export type UserRole = 'GURU' | 'OPERATOR' | 'KEPALA_SEKOLAH' | 'ADMIN';
export type AttendanceStatus = 'HADIR' | 'TERLAMBAT' | 'IZIN' | 'SAKIT' | 'CUTI' | 'ALPHA';
export type LeaveType = 'CUTI' | 'IZIN' | 'SAKIT';
export type LeaveStatus = 'PENDING' | 'APPROVED' | 'REJECTED';

export interface AuthUser {
	id: string;
	nip: string | null;
	full_name: string;
	email: string;
	role: UserRole;
	auth_provider: 'LOCAL' | 'GOOGLE_SSO';
	can_attend: boolean;
	is_active: boolean;
}

export interface MonitoringKpi {
	total_teachers: number;
	hadir: number;
	terlambat: number;
	izin_cuti_sakit: number;
	belum_absen: number;
}

export interface MonitoringTeacherRow {
	user_id: string;
	nip: string | null;
	full_name: string;
	email: string;
	status: AttendanceStatus | null;
	check_in_at: string | null;
	check_out_at: string | null;
	check_in_distance_m: number | null;
	late_minutes: number;
	geofence_bypassed: boolean;
}

export interface MonitoringTodayResponse {
	date: string;
	timezone: string;
	geofence_enabled: boolean;
	school_name: string;
	kpi: MonitoringKpi;
	records: MonitoringTeacherRow[];
}

export interface AttendanceSseEvent {
	event_type: 'CHECK_IN' | 'CHECK_OUT';
	user_id: string;
	full_name: string;
	status: AttendanceStatus;
	timestamp: string;
	late_minutes: number;
	geofence_bypassed: boolean;
}

export interface LeaveRequestItem {
	id: string;
	user_id: string;
	full_name: string | null;
	nip: string | null;
	email: string | null;
	leave_type: LeaveType;
	start_date: string;
	end_date: string;
	reason: string;
	attachment_url: string | null;
	status: LeaveStatus;
	reviewed_by: string | null;
	review_note: string | null;
	reviewed_at: string | null;
	created_at: string;
}

export interface RecapSummaryItem {
	user_id: string;
	nip: string | null;
	full_name: string;
	effective_days: number;
	hadir: number;
	terlambat: number;
	izin: number;
	sakit: number;
	cuti: number;
	alpha: number;
	total_late_minutes: number;
}

export interface RecapDailyItem {
	user_id: string;
	nip: string | null;
	full_name: string;
	work_date: string;
	effective_status: string;
	check_in_at: string | null;
	check_out_at: string | null;
	late_minutes: number;
	geofence_bypassed: boolean;
}

export interface RecapResponse {
	start_date: string;
	end_date: string;
	summary: RecapSummaryItem[];
	daily: RecapDailyItem[];
}

export interface SchoolSettingsResponse {
	profile: {
		school_name: string;
		npsn: string | null;
		accreditation: string | null;
		address: string;
		city: string;
		province: string;
		postal_code: string | null;
		phone: string | null;
		email: string | null;
		website: string | null;
		principal_name: string | null;
		principal_nip: string | null;
		logo_key: string | null;
		logo_url: string | null;
	};
	geofence: {
		latitude: number;
		longitude: number;
		radius_meters: number;
		geofence_enabled: boolean;
		operator_can_toggle_geofence: boolean;
	};
	schedule: {
		check_in_start: string;
		check_in_deadline: string;
		check_out_start: string;
		timezone: string;
		working_days: number[];
	};
	updated_at: string;
}

export interface HolidayItem {
	id: string;
	holiday_date: string;
	description: string;
	created_at: string;
}

export interface BroadcastHistoryItem {
	batch_id: string | null;
	title: string;
	body: string;
	recipients_count: number;
	created_by_name: string | null;
	created_at: string;
}

export interface AuditLogItem {
	id: string;
	actor_id: string | null;
	actor_name: string | null;
	action: string;
	target_type: string | null;
	target_id: string | null;
	metadata: Record<string, unknown>;
	created_at: string;
}

export class ApiError extends Error {
	code: string;
	status: number;
	details?: Record<string, unknown>;

	constructor(status: number, code: string, message: string, details?: Record<string, unknown>) {
		super(message);
		this.status = status;
		this.code = code;
		this.details = details;
	}
}

export async function apiFetch<T>(
	path: string,
	init: RequestInit = {},
	customFetch: typeof fetch = fetch,
	retryOn401 = true
): Promise<T> {
	const headers = new Headers(init.headers);
	if (!(init.body instanceof FormData) && !headers.has('Content-Type') && init.body) {
		headers.set('Content-Type', 'application/json');
	}

	const resp = await customFetch(`/api/v1${path}`, {
		...init,
		headers,
		credentials: 'include'
	});

	if (resp.status === 401 && retryOn401 && !path.startsWith('/auth/')) {
		const refreshResp = await customFetch('/api/v1/auth/refresh', {
			method: 'POST',
			credentials: 'include'
		});
		if (refreshResp.ok) {
			return apiFetch<T>(path, init, customFetch, false);
		}
	}

	if (!resp.ok) {
		let code = 'API_ERROR';
		let message = `Permintaan gagal (${resp.status})`;
		let details: Record<string, unknown> | undefined;
		try {
			const errJson = await resp.json();
			if (errJson?.error) {
				code = errJson.error.code ?? code;
				message = errJson.error.message ?? message;
				details = errJson.error.details;
			}
		} catch {
			// ignore non-json body
		}
		throw new ApiError(resp.status, code, message, details);
	}

	if (resp.status === 204) {
		return undefined as T;
	}

	return (await resp.json()) as T;
}

export function subscribeAttendanceSse(
	onEvent: (ev: AttendanceSseEvent) => void,
	onStatusChange: (connected: boolean) => void
): () => void {
	const es = new EventSource('/api/v1/realtime/attendance', { withCredentials: true });

	es.onopen = () => {
		onStatusChange(true);
	};

	es.addEventListener('attendance', (ev) => {
		try {
			const parsed = JSON.parse((ev as MessageEvent).data) as AttendanceSseEvent;
			onEvent(parsed);
		} catch {
			// ignore malformed event
		}
	});

	es.onerror = () => {
		onStatusChange(false);
	};

	return () => {
		es.close();
	};
}
