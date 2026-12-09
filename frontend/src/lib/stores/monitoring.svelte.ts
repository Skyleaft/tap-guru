import {
	apiFetch,
	subscribeAttendanceSse,
	type AttendanceSseEvent,
	type MonitoringTodayResponse
} from '$lib/api/client';

class MonitoringStore {
	data = $state<MonitoringTodayResponse | null>(null);
	loading = $state(false);
	error = $state<string | null>(null);
	sseConnected = $state(false);
	lastEvent = $state<AttendanceSseEvent | null>(null);

	private unsubscribe: (() => void) | null = null;
	private wasDisconnected = false;

	async refresh() {
		this.loading = true;
		this.error = null;
		try {
			this.data = await apiFetch<MonitoringTodayResponse>('/web/monitoring/today');
		} catch (e) {
			this.error = e instanceof Error ? e.message : 'Gagal memuat data monitoring.';
		} finally {
			this.loading = false;
		}
	}

	connectSse() {
		if (this.unsubscribe) return;
		this.unsubscribe = subscribeAttendanceSse(
			(ev) => {
				this.lastEvent = ev;
				this.applySseEvent(ev);
			},
			(connected) => {
				const reconnected = connected && this.wasDisconnected;
				this.sseConnected = connected;
				if (!connected) {
					this.wasDisconnected = true;
				} else if (reconnected) {
					this.wasDisconnected = false;
					void this.refresh();
				}
			}
		);
	}

	disconnectSse() {
		if (this.unsubscribe) {
			this.unsubscribe();
			this.unsubscribe = null;
		}
		this.sseConnected = false;
	}

	private applySseEvent(ev: AttendanceSseEvent) {
		if (!this.data) {
			void this.refresh();
			return;
		}

		const idx = this.data.records.findIndex((r) => r.user_id === ev.user_id);
		if (idx === -1) {
			void this.refresh();
			return;
		}

		const current = this.data.records[idx];
		const updatedRow = {
			...current,
			status: ev.status,
			late_minutes: ev.late_minutes,
			geofence_bypassed: ev.geofence_bypassed,
			check_in_at: ev.event_type === 'CHECK_IN' ? ev.timestamp : current.check_in_at,
			check_out_at: ev.event_type === 'CHECK_OUT' ? ev.timestamp : current.check_out_at
		};

		const nextRecords = [
			updatedRow,
			...this.data.records.filter((r) => r.user_id !== ev.user_id)
		];

		let hadir = 0;
		let terlambat = 0;
		let izin_cuti_sakit = 0;
		let belum_absen = 0;
		for (const row of nextRecords) {
			if (row.status === 'HADIR') hadir += 1;
			else if (row.status === 'TERLAMBAT') terlambat += 1;
			else if (row.status === 'IZIN' || row.status === 'SAKIT' || row.status === 'CUTI') {
				izin_cuti_sakit += 1;
			} else {
				belum_absen += 1;
			}
		}

		this.data = {
			...this.data,
			kpi: {
				total_teachers: nextRecords.length,
				hadir,
				terlambat,
				izin_cuti_sakit,
				belum_absen
			},
			records: nextRecords
		};
	}
}

export const monitoringStore = new MonitoringStore();
