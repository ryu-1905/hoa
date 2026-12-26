<script lang="ts">
	import { enhance, type SubmitFunction } from '$app/forms';
	import type { Snippet } from 'svelte';
	import Alert from './Alert.svelte';

	interface Props {
		title: string;
		subtitle: string;
		notice?: { type: 'info' | 'error' | 'success'; text: string } | null;
		method?: 'post' | 'get';
		enhanceFn?: SubmitFunction;
		children: Snippet;
		actions?: Snippet;
		footer?: Snippet;
	}

	let {
		title,
		subtitle,
		notice = null,
		method = 'post',
		enhanceFn,
		children,
		actions,
		footer
	}: Props = $props();
</script>

<header class="auth-header">
	<h1>{title}</h1>
	<p>{subtitle}</p>
</header>

{#if notice}
	<div class="notice-wrap">
		<Alert variant={notice.type}>{notice.text}</Alert>
	</div>
{/if}

<form class="auth-form" {method} {@attach enhance(enhanceFn)} novalidate>
	{@render children()}

	{#if actions}
		<div class="auth-actions">
			{@render actions()}
		</div>
	{/if}
</form>

{#if footer}
	<p class="auth-footer">
		{@render footer()}
	</p>
{/if}

<style>
	.auth-header h1 {
		margin: 0 0 0.35rem;
		font-size: 1.55rem;
		font-weight: 700;
		letter-spacing: -0.02em;
	}

	.auth-header p {
		margin: 0;
		font-size: 0.95rem;
		color: var(--text-secondary);
		line-height: 1.5;
	}

	.notice-wrap {
		margin-top: 1.25rem;
	}

	.auth-form {
		margin-top: 1.5rem;
		display: flex;
		flex-direction: column;
		gap: 1.15rem;
	}

	.auth-actions {
		margin-top: 0.35rem;
	}

	.auth-footer {
		margin: 1.35rem 0 0;
		text-align: center;
		font-size: 0.9rem;
		color: var(--text-secondary);
	}

	.auth-footer :global(a) {
		color: #a5b4fc;
		font-weight: 600;
		text-decoration: none;
	}

	.auth-footer :global(a:hover) {
		text-decoration: underline;
	}

	.auth-footer :global(a:focus-visible) {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
		border-radius: 4px;
	}
</style>
