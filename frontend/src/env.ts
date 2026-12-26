import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
	API_URL: {
		description: 'URL nội bộ của Rust backend cho các request server-to-server',
		schema: (value) => (value?.trim() || 'http://localhost:3000').replace(/\/+$/, '')
	}
});
