<script lang="ts">
	interface Props {
		intense?: boolean;
	}
	let { intense = false }: Props = $props();
</script>

<div class="aurora-stage" class:intense aria-hidden="true">
	<div class="blob blob-primary"></div>
	<div class="blob blob-secondary"></div>
	<div class="blob blob-tertiary"></div>
</div>

<style>
	.aurora-stage {
		position: fixed;
		inset: 0;
		z-index: -1;
		overflow: hidden;
		pointer-events: none;
		background: var(--m3c-surface);
	}

	.blob {
		position: absolute;
		border-radius: 50%;
		filter: blur(88px);
		opacity: 0.58;
		will-change: transform, opacity;
	}

	.aurora-stage.intense .blob {
		opacity: 0.72;
	}

	.blob-primary {
		width: min(55vw, 680px);
		height: min(55vw, 680px);
		top: -14%;
		left: -10%;
		background: radial-gradient(
			circle at 35% 35%,
			var(--m3-scheme-primary-container),
			transparent 70%
		);
		animation: driftPrimary 20s ease-in-out infinite alternate;
	}

	.blob-secondary {
		width: min(52vw, 640px);
		height: min(52vw, 640px);
		bottom: -16%;
		right: -8%;
		background: radial-gradient(
			circle at 65% 65%,
			var(--m3-scheme-secondary-container),
			transparent 70%
		);
		animation: driftSecondary 24s ease-in-out infinite alternate;
	}

	.blob-tertiary {
		width: min(44vw, 520px);
		height: min(44vw, 520px);
		top: 32%;
		left: 42%;
		background: radial-gradient(
			circle at 50% 50%,
			var(--m3-scheme-tertiary-container),
			transparent 70%
		);
		animation: driftTertiary 28s ease-in-out infinite alternate;
	}

	@keyframes driftPrimary {
		0% {
			transform: translate3d(0, 0, 0) scale(1);
		}
		100% {
			transform: translate3d(6vw, 5vh, 0) scale(1.12);
		}
	}

	@keyframes driftSecondary {
		0% {
			transform: translate3d(0, 0, 0) scale(1);
		}
		100% {
			transform: translate3d(-6vw, -4vh, 0) scale(1.1);
		}
	}

	@keyframes driftTertiary {
		0% {
			transform: translate3d(0, 0, 0) scale(0.95);
		}
		100% {
			transform: translate3d(-4vw, 6vh, 0) scale(1.08);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.blob {
			animation: none !important;
			transform: none !important;
		}
	}
</style>
