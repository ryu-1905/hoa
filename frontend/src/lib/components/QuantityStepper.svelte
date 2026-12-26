<script lang="ts">
	import { enhance, type SubmitFunction } from '$app/forms';
	import { formatQuantity } from '#lib/types/inventory.js';

	interface Props {
		itemId: string;
		itemName: string;
		quantity: number;
		unit: string;
		busy?: boolean;
		action?: string;
		enhanceFn: SubmitFunction;
	}

	let {
		itemId,
		itemName,
		quantity,
		unit,
		busy = false,
		action = '?/adjustQuantity',
		enhanceFn
	}: Props = $props();
</script>

<div class="stepper">
	<form method="post" {action} {@attach enhance(enhanceFn)}>
		<input type="hidden" name="id" value={itemId} />
		<input type="hidden" name="delta" value="-1" />
		<button
			type="submit"
			class="step-btn"
			aria-label={`Giảm 1 ${itemName}`}
			disabled={busy || quantity <= 0}
		>
			−
		</button>
	</form>

	<span class="qty-display">
		<strong>{formatQuantity(quantity)}</strong>
		<span>{unit}</span>
	</span>

	<form method="post" {action} {@attach enhance(enhanceFn)}>
		<input type="hidden" name="id" value={itemId} />
		<input type="hidden" name="delta" value="1" />
		<button type="submit" class="step-btn" aria-label={`Tăng 1 ${itemName}`} disabled={busy}>
			+
		</button>
	</form>
</div>

<style>
	.stepper {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
	}

	.step-btn {
		width: 42px;
		height: 42px;
		border-radius: var(--radius-md);
		border: 1px solid var(--border-strong);
		background: var(--bg-surface);
		color: var(--text-primary);
		font-size: 1.2rem;
		font-weight: 600;
		cursor: pointer;
		display: grid;
		place-items: center;
		transition:
			background-color 140ms ease,
			border-color 140ms ease;
	}

	.step-btn:hover:not(:disabled) {
		background: var(--accent-soft);
		border-color: rgba(129, 140, 248, 0.5);
	}

	.step-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.step-btn:disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}

	.qty-display {
		min-width: 64px;
		text-align: center;
		display: flex;
		flex-direction: column;
		line-height: 1.15;
	}

	.qty-display strong {
		font-size: 1.05rem;
		color: var(--text-primary);
	}

	.qty-display span {
		font-size: 0.76rem;
		color: var(--text-secondary);
	}

	@media (prefers-reduced-motion: reduce) {
		.step-btn {
			transition: none;
		}
	}
</style>
