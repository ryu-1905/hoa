<script lang="ts">
	import { enhance, type SubmitFunction } from '$app/forms';
	import {
		Alert,
		Button,
		ConfirmDialog,
		FormField,
		PageHeader,
		SectionCard,
		Toast
	} from '#lib/components/index.js';
	import type { Location } from '#lib/types/inventory.js';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();

	let newName = $state('');
	let adding = $state(false);
	let editingId = $state('');
	let editingName = $state('');
	let busyId = $state('');
	let pendingDelete = $state<Location | null>(null);
	let deleting = $state(false);
	let deleteFormEl = $state<HTMLFormElement | null>(null);

	const locations = $derived(data.locationsData?.locations ?? []);

	const handleAddEnhance: SubmitFunction = () => {
		adding = true;
		return async ({ result, update }) => {
			await update({ reset: false });
			adding = false;
			if (result.type === 'success') {
				newName = '';
			}
		};
	};

	function startEdit(loc: Location) {
		editingId = loc.id;
		editingName = loc.name;
	}

	function makeBusyEnhance(id: string, clearEdit = false): SubmitFunction {
		return () => {
			busyId = id;
			return async ({ result, update }) => {
				await update({ reset: false });
				busyId = '';
				if (clearEdit && result.type === 'success') {
					editingId = '';
					editingName = '';
				}
			};
		};
	}

	const handleDeleteEnhance: SubmitFunction = () => {
		deleting = true;
		return async ({ update }) => {
			await update({ reset: false });
			deleting = false;
			pendingDelete = null;
		};
	};
</script>

<svelte:head>
	<title>Vị trí cất đồ</title>
</svelte:head>

<div class="locations-page">
	<PageHeader
		title="Vị trí cất đồ"
		description="Tùy chỉnh các khu vực trong nhà (tủ lạnh, tủ bếp, kho...). Xóa vị trí không làm mất đồ."
	/>

	{#if data.error}
		<Alert variant="error">{data.error}</Alert>
	{/if}

	<SectionCard>
		<form
			method="post"
			action="?/createLocation"
			class="add-form"
			{@attach enhance(handleAddEnhance)}
		>
			<div class="add-field">
				<FormField
					id="new-location"
					name="name"
					label="Thêm vị trí mới"
					placeholder="Ví dụ: Ban công, Phòng ngủ..."
					required
					bind:value={newName}
				/>
			</div>
			<Button type="submit" loading={adding} class="add-btn">
				{adding ? 'Đang thêm...' : 'Thêm'}
			</Button>
		</form>
	</SectionCard>

	<SectionCard>
		<h2 class="list-title">Danh sách vị trí ({locations.length})</h2>

		{#if locations.length === 0}
			<p class="empty-text">Chưa có vị trí nào. Hãy thêm vị trí đầu tiên ở trên.</p>
		{:else}
			<ul class="loc-list">
				{#each locations as loc (loc.id)}
					<li class="loc-row">
						{#if editingId === loc.id}
							<form
								method="post"
								action="?/updateLocation"
								class="edit-form"
								{@attach enhance(makeBusyEnhance(loc.id, true))}
							>
								<input type="hidden" name="id" value={loc.id} />
								<input
									type="text"
									name="name"
									class="inline-input"
									required
									aria-label="Tên vị trí mới"
									bind:value={editingName}
								/>
								<Button type="submit" loading={busyId === loc.id}>Lưu</Button>
								<Button
									type="button"
									variant="ghost"
									onclick={() => {
										editingId = '';
										editingName = '';
									}}
								>
									Hủy
								</Button>
							</form>
						{:else}
							<span class="loc-name">{loc.name}</span>
							<div class="loc-actions">
								<Button type="button" variant="link" onclick={() => startEdit(loc)}>Sửa</Button>
								<Button
									type="button"
									variant="danger-link"
									disabled={busyId === loc.id}
									onclick={() => (pendingDelete = loc)}
								>
									Xóa
								</Button>
							</div>
						{/if}
					</li>
				{/each}
			</ul>
		{/if}
	</SectionCard>

	<form
		method="post"
		action="?/deleteLocation"
		class="hidden-form"
		bind:this={deleteFormEl}
		{@attach enhance(handleDeleteEnhance)}
	>
		<input type="hidden" name="id" value={pendingDelete?.id ?? ''} />
	</form>

	<ConfirmDialog
		open={pendingDelete !== null}
		title="Xóa vị trí cất đồ?"
		message={pendingDelete
			? `Xóa vị trí "${pendingDelete.name}"? Các món đồ bên trong vẫn được giữ nguyên (chỉ bỏ gán vị trí).`
			: ''}
		confirmLabel="Xóa"
		loading={deleting}
		onCancel={() => (pendingDelete = null)}
		onConfirm={() => deleteFormEl?.requestSubmit()}
	/>

	<Toast notice={form?.notice} />
</div>

<style>
	.locations-page {
		width: 100%;
		max-width: 820px;
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}

	.add-form {
		display: flex;
		align-items: flex-end;
		gap: 0.75rem;
	}

	.add-field {
		flex: 1;
		min-width: 0;
	}

	.list-title {
		margin: 0 0 1rem;
		font-size: 1.1rem;
		font-weight: 700;
	}

	.empty-text {
		margin: 0;
		font-size: 0.92rem;
		color: var(--text-secondary);
	}

	.loc-list {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
	}

	.loc-row {
		min-height: 54px;
		padding: 0.75rem 0.95rem;
		border-radius: var(--radius-md);
		background: var(--bg-input);
		border: 1px solid var(--border-subtle);
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
	}

	.loc-name {
		font-size: 0.96rem;
		font-weight: 600;
		color: var(--text-primary);
	}

	.loc-actions {
		display: flex;
		align-items: center;
		gap: 0.9rem;
	}

	.edit-form {
		width: 100%;
		display: flex;
		align-items: center;
		gap: 0.55rem;
		flex-wrap: wrap;
	}

	.inline-input {
		flex: 1;
		min-width: 140px;
		min-height: 42px;
		padding: 0.5rem 0.75rem;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-md);
		background: var(--bg-surface);
		color: var(--text-primary);
		font-size: 0.94rem;
	}

	.inline-input:focus {
		outline: none;
		border-color: var(--accent);
		box-shadow: 0 0 0 3px var(--accent-soft);
	}

	.hidden-form {
		display: none;
	}

	@media (max-width: 480px) {
		.add-form {
			flex-direction: column;
			align-items: stretch;
		}
	}
</style>
