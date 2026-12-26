<script lang="ts">
	export interface ToastNotice {
		type: 'info' | 'error' | 'success';
		text: string;
	}

	interface Props {
		notice: ToastNotice | null | undefined;
		durationMs?: number;
	}

	let { notice, durationMs = 2800 }: Props = $props();

	let visible = $state(false);
	let activeNotice = $state<ToastNotice | null>(null);

	$effect(() => {
		if (!notice) return;
		activeNotice = notice;
		visible = true;

		const timer = setTimeout(() => {
			visible = false;
		}, durationMs);

		return () => clearTimeout(timer);
	});
</script>

{#if visible && activeNotice}
	<div
		class={['toast', `toast-${activeNotice.type}`]}
		role={activeNotice.type === 'error' ? 'alert' : 'status'}
		aria-live={activeNotice.type === 'error' ? 'assertive' : 'polite'}
	>
		<span class="toast-text">{activeNotice.text}</span>
		<button
			type="button"
			class="toast-close"
			aria-label="Đóng thông báo"
			onclick={() => (visible = false)}
		>
			<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
				<path d="M6 6l12 12M18 6L6 18" stroke-linecap="round" />
			</svg>
		</button>
	</div>
{/if}

<style>
	.toast {
		position: fixed;
		right: 1.25rem;
		bottom: 1.25rem;
		z-index: 80;
		max-width: 380px;
		padding: 0.75rem 0.85rem 0.75rem 1rem;
		border-radius: var(--radius-md);
		border: 1px solid var(--border-strong);
		background: #161f33;
		box-shadow: 0 18px 42px rgba(0, 0, 0, 0.6);
		display: flex;
		align-items: center;
		gap: 0.65rem;
		font-size: 0.89rem;
		line-height: 1.4;
		animation: toast-in 160ms ease-out;
	}

	@keyframes toast-in {
		from {
			opacity: 0;
			transform: translateY(10px);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}

	.toast-success {
		border-color: var(--success-border);
		background: linear-gradient(var(--success-bg), var(--success-bg)), #121826;
		color: var(--success-text);
	}

	.toast-error {
		border-color: var(--danger-border);
		background: linear-gradient(var(--danger-bg), var(--danger-bg)), #121826;
		color: var(--danger);
	}

	.toast-info {
		border-color: var(--info-border);
		background: linear-gradient(var(--info-bg), var(--info-bg)), #121826;
		color: var(--info-text);
	}

	.toast-text {
		flex: 1;
		min-width: 0;
	}

	.toast-close {
		flex-shrink: 0;
		width: 28px;
		height: 28px;
		padding: 0;
		border: none;
		border-radius: 6px;
		background: transparent;
		color: currentColor;
		opacity: 0.75;
		display: grid;
		place-items: center;
		cursor: pointer;
	}

	.toast-close:hover {
		opacity: 1;
		background: rgba(255, 255, 255, 0.08);
	}

	.toast-close svg {
		width: 16px;
		height: 16px;
	}

	@media (max-width: 768px) {
		.toast {
			left: 1rem;
			right: 1rem;
			bottom: calc(4.75rem + env(safe-area-inset-bottom));
			max-width: none;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.toast {
			animation: none;
		}
	}
</style>
