import { API_URL } from '$app/env/private';

export type ApiMethod = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';

export type ApiResult<T> =
	| { ok: true; status: number; data: T; headers: Headers }
	| { ok: false; status: number; message: string; details?: unknown; headers?: Headers };

export interface ApiRequestOptions {
	method?: ApiMethod;
	body?: unknown;
	headers?: HeadersInit;
	cookie?: string;
	token?: string;
	timeoutMs?: number;
	fetch?: typeof globalThis.fetch;
}

const DEFAULT_TIMEOUT_MS = 10_000;

function buildUrl(endpoint: string): string {
	const path = endpoint.startsWith('/') ? endpoint : `/${endpoint}`;
	return `${API_URL}${path}`;
}

function extractErrorMessage(payload: unknown, fallback: string): string {
	if (typeof payload === 'string' && payload.trim()) {
		return payload.trim();
	}

	if (typeof payload === 'object' && payload !== null) {
		const record = payload as Record<string, unknown>;
		if (typeof record.message === 'string' && record.message.trim()) {
			return record.message.trim();
		}
		if (typeof record.error === 'string' && record.error.trim()) {
			return record.error.trim();
		}
	}

	return fallback;
}

async function parseBody(response: Response): Promise<unknown> {
	if (response.status === 204) {
		return undefined;
	}

	const contentType = response.headers.get('content-type') ?? '';
	try {
		if (contentType.includes('application/json')) {
			return await response.json();
		}
		const text = await response.text();
		return text || undefined;
	} catch {
		return undefined;
	}
}

export async function apiRequest<T>(
	endpoint: string,
	options: ApiRequestOptions = {}
): Promise<ApiResult<T>> {
	const {
		method = 'GET',
		body,
		headers: initHeaders,
		cookie,
		token,
		timeoutMs = DEFAULT_TIMEOUT_MS,
		fetch: fetchFn = globalThis.fetch
	} = options;

	const headers = new Headers(initHeaders);
	if (!headers.has('Accept')) {
		headers.set('Accept', 'application/json');
	}
	if (body !== undefined && !headers.has('Content-Type')) {
		headers.set('Content-Type', 'application/json');
	}
	if (cookie && !headers.has('Cookie')) {
		headers.set('Cookie', cookie);
	}
	if (token && !headers.has('Authorization')) {
		headers.set('Authorization', `Bearer ${token}`);
	}

	let response: Response;
	try {
		response = await fetchFn(buildUrl(endpoint), {
			method,
			headers,
			body: body === undefined ? undefined : JSON.stringify(body),
			signal: AbortSignal.timeout(timeoutMs)
		});
	} catch (err) {
		const isTimeout = err instanceof Error && err.name === 'TimeoutError';
		return {
			ok: false,
			status: 503,
			message: isTimeout
				? 'Kết nối tới máy chủ backend bị quá thời gian.'
				: 'Không thể kết nối tới máy chủ backend.'
		};
	}

	const payload = await parseBody(response);

	if (!response.ok) {
		return {
			ok: false,
			status: response.status,
			message: extractErrorMessage(payload, `Yêu cầu thất bại (HTTP ${response.status}).`),
			details: payload,
			headers: response.headers
		};
	}

	return {
		ok: true,
		status: response.status,
		data: payload as T,
		headers: response.headers
	};
}

export function apiGet<T>(
	endpoint: string,
	options: Omit<ApiRequestOptions, 'method' | 'body'> = {}
): Promise<ApiResult<T>> {
	return apiRequest<T>(endpoint, { ...options, method: 'GET' });
}

export function apiPost<T>(
	endpoint: string,
	body?: unknown,
	options: Omit<ApiRequestOptions, 'method' | 'body'> = {}
): Promise<ApiResult<T>> {
	return apiRequest<T>(endpoint, { ...options, method: 'POST', body });
}

export function apiPut<T>(
	endpoint: string,
	body?: unknown,
	options: Omit<ApiRequestOptions, 'method' | 'body'> = {}
): Promise<ApiResult<T>> {
	return apiRequest<T>(endpoint, { ...options, method: 'PUT', body });
}

export function apiPatch<T>(
	endpoint: string,
	body?: unknown,
	options: Omit<ApiRequestOptions, 'method' | 'body'> = {}
): Promise<ApiResult<T>> {
	return apiRequest<T>(endpoint, { ...options, method: 'PATCH', body });
}

export function apiDelete<T>(
	endpoint: string,
	options: Omit<ApiRequestOptions, 'method' | 'body'> = {}
): Promise<ApiResult<T>> {
	return apiRequest<T>(endpoint, { ...options, method: 'DELETE' });
}
