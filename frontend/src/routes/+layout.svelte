<script lang="ts">
	import '../app.css';
	import { Snackbar } from 'm3-svelte';

	let { children } = $props();
</script>

{@render children()}
<Snackbar />
