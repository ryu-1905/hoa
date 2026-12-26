<script lang="ts">
	import type { Snippet } from 'svelte';
	import BrandIcon from './BrandIcon.svelte';

	interface Props {
		children: Snippet;
	}

	let { children }: Props = $props();
</script>

<main class="auth-page">
	<section class="auth-card">
		<div class="brand-mark" aria-hidden="true">
			<BrandIcon size={24} />
		</div>

		{@render children()}
	</section>
</main>

<style>
	.auth-page {
		min-height: 100dvh;
		display: grid;
		place-items: center;
		padding: 1.25rem;
		background:
			radial-gradient(circle at 15% 18%, rgba(99, 102, 241, 0.16), transparent 44%),
			radial-gradient(circle at 86% 84%, rgba(56, 189, 248, 0.1), transparent 42%), var(--bg-base);
	}

	.auth-card {
		width: 100%;
		max-width: 420px;
		background: var(--bg-surface);
		border: 1px solid var(--border-subtle);
		border-radius: var(--radius-lg);
		box-shadow: var(--shadow-card);
		padding: 2rem 1.75rem;
	}

	.brand-mark {
		width: 44px;
		height: 44px;
		border-radius: 12px;
		background: var(--accent-soft);
		color: #a5b4fc;
		display: grid;
		place-items: center;
		margin-bottom: 1.25rem;
	}

	@media (max-width: 440px) {
		.auth-card {
			padding: 1.6rem 1.25rem;
		}
	}
</style>
