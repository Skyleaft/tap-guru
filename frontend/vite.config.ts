import adapter from '@sveltejs/adapter-bun';
import { sveltekit } from '@sveltejs/kit/vite';
import { functionsMixins } from 'vite-plugin-functions-mixins';
import { defineConfig } from 'vite';

export default defineConfig({
	build: {
		cssTarget: 'esnext'
	},
	plugins: [
		sveltekit({
			adapter: adapter({
				out: 'build'
			}),
			alias: {
				$lib: 'src/lib'
			}
		}),
		functionsMixins({ deps: ['m3-svelte'] })
	],
	server: {
		port: 5173,
		proxy: {
			'/api/v1': {
				target: 'http://127.0.0.1:8080',
				changeOrigin: true
			}
		}
	}
});
