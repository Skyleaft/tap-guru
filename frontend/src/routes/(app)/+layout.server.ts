import { redirect } from '@sveltejs/kit';
import type { LayoutServerLoad } from './$types';
import type { AuthUser, SchoolSettingsResponse } from '$lib/api/client';

const runtimeEnv = (
	globalThis as { process?: { env?: Record<string, string | undefined> } }
).process?.env;
const INTERNAL_API = runtimeEnv?.API_INTERNAL_URL ?? 'http://127.0.0.1:8080';

export const load: LayoutServerLoad = async ({ request, url }) => {
	const cookie = request.headers.get('cookie') ?? '';
	const headers: Record<string, string> = cookie ? { cookie } : {};

	const fetchApi = async (path: string) => {
		try {
			return await fetch(`${INTERNAL_API}/api/v1${path}`, { headers });
		} catch {
			return null;
		}
	};

	let meResp = await fetchApi('/auth/me');
	if (!meResp || meResp.status === 401) {
		// Attempt refresh using refresh cookie if available
		const refreshResp = await fetch(`${INTERNAL_API}/api/v1/auth/refresh`, {
			method: 'POST',
			headers
		}).catch(() => null);

		if (refreshResp && refreshResp.ok) {
			const data = (await refreshResp.json()) as { access_token: string; user: AuthUser };
			const settingsResp = await fetch(`${INTERNAL_API}/api/v1/web/settings`, {
				headers: {
					...headers,
					Authorization: `Bearer ${data.access_token}`
				}
			}).catch(() => null);
			const settings =
				settingsResp && settingsResp.ok
					? ((await settingsResp.json()) as SchoolSettingsResponse)
					: null;
			return {
				user: data.user,
				settings
			};
		}

		throw redirect(307, `/login?next=${encodeURIComponent(url.pathname)}`);
	}

	if (!meResp.ok) {
		throw redirect(307, '/login');
	}

	const user = (await meResp.json()) as AuthUser;
	if (user.role === 'GURU') {
		throw redirect(307, '/login');
	}

	const settingsResp = await fetchApi('/web/settings');
	const settings =
		settingsResp && settingsResp.ok
			? ((await settingsResp.json()) as SchoolSettingsResponse)
			: null;

	return {
		user,
		settings
	};
};
