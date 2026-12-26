<script lang="ts">
	import { enhance, type SubmitFunction } from '$app/forms';
	import {
		Alert,
		Button,
		ConfirmDialog,
		FormField,
		PageHeader,
		SectionCard,
		StatusBadge,
		Toast
	} from '#lib/components/index.js';
	import { formatDateTimeVi } from '#lib/types/inventory.js';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();

	let householdName = $derived(data.detail?.household.name ?? '');
	let inviteCodeInput = $state('');
	let copiedCode = $state('');
	let savingName = $state(false);
	let creatingInvite = $state(false);
	let joining = $state(false);
	let busyKey = $state('');
	let pendingAction = $state<{
		kind: 'member' | 'leave' | 'invite';
		id: string;
		title: string;
		message: string;
		confirmLabel: string;
	} | null>(null);
	let confirming = $state(false);
	let confirmFormEl = $state<HTMLFormElement | null>(null);

	const isOwner = $derived(data.detail?.current_user_role === 'owner');
	const members = $derived(data.detail?.members ?? []);
	const invites = $derived(data.detail?.invites ?? []);

	const handleRenameEnhance: SubmitFunction = () => {
		savingName = true;
		return async ({ update }) => {
			await update({ reset: false });
			savingName = false;
		};
	};

	const handleInviteEnhance: SubmitFunction = () => {
		creatingInvite = true;
		return async ({ update }) => {
			await update({ reset: false });
			creatingInvite = false;
		};
	};

	const handleJoinEnhance: SubmitFunction = () => {
		joining = true;
		return async ({ result, update }) => {
			await update({ reset: false });
			joining = false;
			if (result.type === 'success') {
				inviteCodeInput = '';
			}
		};
	};

	const handleConfirmEnhance: SubmitFunction = () => {
		confirming = true;
		return async ({ update }) => {
			await update({ reset: false });
			confirming = false;
			pendingAction = null;
		};
	};

	async function copyCode(code: string) {
		try {
			await navigator.clipboard.writeText(code);
			copiedCode = code;
			setTimeout(() => {
				if (copiedCode === code) copiedCode = '';
			}, 2000);
		} catch {
			copiedCode = '';
		}
	}
</script>

<svelte:head>
	<title>Gia đình</title>
</svelte:head>

<div class="household-page">
	<PageHeader
		title="Hộ gia đình"
		description="Dùng chung một kho đồ và danh sách đi chợ với các thành viên trong nhà."
	/>

	{#if data.error}
		<Alert variant="error">{data.error}</Alert>
	{/if}

	{#if data.detail}
		<SectionCard>
			<div class="section-head">
				<div>
					<h2 class="section-title">{data.detail.household.name}</h2>
					<p class="section-sub">
						{members.length} thành viên · Vai trò của bạn:
						<strong>{isOwner ? 'Chủ hộ' : 'Thành viên'}</strong>
					</p>
				</div>
				<StatusBadge variant={isOwner ? 'success' : 'neutral'}>
					{isOwner ? 'Chủ hộ' : 'Thành viên'}
				</StatusBadge>
			</div>

			{#if isOwner}
				<form
					method="post"
					action="?/renameHousehold"
					class="inline-form"
					{@attach enhance(handleRenameEnhance)}
				>
					<div class="grow">
						<FormField
							id="household-name"
							name="name"
							label="Đổi tên hộ gia đình"
							required
							bind:value={householdName}
						/>
					</div>
					<Button type="submit" variant="secondary" loading={savingName}>
						{savingName ? 'Đang lưu...' : 'Lưu tên'}
					</Button>
				</form>
			{/if}
		</SectionCard>

		<SectionCard>
			<h2 class="section-title">Thành viên ({members.length})</h2>
			<ul class="member-list">
				{#each members as member (member.user_id)}
					<li class="member-row">
						<div class="member-info">
							<div class="title-line">
								<strong>{member.nickname}</strong>
								<StatusBadge variant={member.role === 'owner' ? 'success' : 'neutral'}>
									{member.role === 'owner' ? 'Chủ hộ' : 'Thành viên'}
								</StatusBadge>
								{#if member.user_id === data.user.id}
									<StatusBadge variant="neutral">Bạn</StatusBadge>
								{/if}
							</div>
							<p class="meta">{member.email}</p>
						</div>

						{#if isOwner && member.user_id !== data.user.id}
							<Button
								type="button"
								variant="danger-link"
								disabled={busyKey === member.user_id}
								onclick={() =>
									(pendingAction = {
										kind: 'member',
										id: member.user_id,
										title: 'Xóa thành viên?',
										message: `Xóa "${member.nickname}" (${member.email}) khỏi hộ gia đình?`,
										confirmLabel: 'Xóa'
									})}
							>
								Xóa
							</Button>
						{:else if !isOwner && member.user_id === data.user.id}
							<Button
								type="button"
								variant="ghost"
								onclick={() =>
									(pendingAction = {
										kind: 'leave',
										id: member.user_id,
										title: 'Rời hộ gia đình?',
										message:
											'Bạn sẽ rời khỏi kho chung này và được tạo lại một kho gia đình riêng mới.',
										confirmLabel: 'Rời đi'
									})}
							>
								Rời gia đình
							</Button>
						{/if}
					</li>
				{/each}
			</ul>
		</SectionCard>

		{#if isOwner}
			<SectionCard>
				<div class="section-head">
					<div>
						<h2 class="section-title">Mời thành viên</h2>
						<p class="section-sub">Gửi mã mời này cho người thân để cùng quản lý kho.</p>
					</div>
					<form method="post" action="?/createInvite" {@attach enhance(handleInviteEnhance)}>
						<Button type="submit" loading={creatingInvite}>
							{creatingInvite ? 'Đang tạo...' : '+ Tạo mã mời (7 ngày)'}
						</Button>
					</form>
				</div>

				{#if invites.length === 0}
					<p class="empty-text">Chưa có mã mời nào đang hoạt động.</p>
				{:else}
					<ul class="member-list">
						{#each invites as inv (inv.code)}
							<li class="member-row">
								<div class="member-info">
									<code class="invite-code">{inv.code}</code>
									<p class="meta">Hết hạn: {formatDateTimeVi(inv.expires_at)}</p>
								</div>
								<div class="invite-actions">
									<Button type="button" variant="secondary" onclick={() => copyCode(inv.code)}>
										{copiedCode === inv.code ? 'Đã sao chép' : 'Sao chép'}
									</Button>
									<Button
										type="button"
										variant="danger-link"
										disabled={busyKey === inv.code}
										onclick={() =>
											(pendingAction = {
												kind: 'invite',
												id: inv.code,
												title: 'Thu hồi mã mời?',
												message: `Mã "${inv.code}" sẽ không còn sử dụng được nữa.`,
												confirmLabel: 'Thu hồi'
											})}
									>
										Thu hồi
									</Button>
								</div>
							</li>
						{/each}
					</ul>
				{/if}
			</SectionCard>
		{/if}

		<SectionCard>
			<h2 class="section-title">Tham gia hộ gia đình khác</h2>
			<p class="section-sub">
				Nếu bạn nhập mã mời của người thân, tài khoản sẽ chuyển sang dùng chung kho của gia đình đó.
			</p>
			<form
				method="post"
				action="?/joinHousehold"
				class="inline-form"
				{@attach enhance(handleJoinEnhance)}
			>
				<div class="grow">
					<FormField
						id="join-code"
						name="code"
						label="Mã mời"
						placeholder="Ví dụ: AB23-CD45"
						required
						bind:value={inviteCodeInput}
					/>
				</div>
				<Button type="submit" loading={joining}>
					{joining ? 'Đang tham gia...' : 'Tham gia'}
				</Button>
			</form>
		</SectionCard>
	{/if}

	<form
		method="post"
		action={pendingAction?.kind === 'invite' ? '?/deleteInvite' : '?/removeMember'}
		class="hidden-form"
		bind:this={confirmFormEl}
		{@attach enhance(handleConfirmEnhance)}
	>
		{#if pendingAction?.kind === 'invite'}
			<input type="hidden" name="code" value={pendingAction.id} />
		{:else}
			<input type="hidden" name="user_id" value={pendingAction?.id ?? ''} />
		{/if}
	</form>

	<ConfirmDialog
		open={pendingAction !== null}
		title={pendingAction?.title ?? ''}
		message={pendingAction?.message ?? ''}
		confirmLabel={pendingAction?.confirmLabel ?? 'Xác nhận'}
		loading={confirming}
		onCancel={() => (pendingAction = null)}
		onConfirm={() => confirmFormEl?.requestSubmit()}
	/>

	<Toast notice={form?.notice} />
</div>

<style>
	.household-page {
		width: 100%;
		max-width: 760px;
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}

	.section-head {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 0.85rem;
		flex-wrap: wrap;
		margin-bottom: 1rem;
	}

	.section-title {
		margin: 0 0 0.25rem;
		font-size: 1.15rem;
		font-weight: 700;
	}

	.section-sub {
		margin: 0 0 1rem;
		font-size: 0.88rem;
		color: var(--text-secondary);
		line-height: 1.45;
	}

	.section-head .section-sub {
		margin-bottom: 0;
	}

	.inline-form {
		display: flex;
		align-items: flex-end;
		gap: 0.75rem;
	}

	.grow {
		flex: 1;
		min-width: 0;
	}

	.member-list {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 0.65rem;
	}

	.member-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.85rem;
		padding: 0.85rem 1rem;
		border-radius: var(--radius-md);
		background: var(--bg-input);
		border: 1px solid var(--border-subtle);
		flex-wrap: wrap;
	}

	.member-info {
		min-width: 0;
	}

	.title-line {
		display: flex;
		align-items: center;
		gap: 0.45rem;
		flex-wrap: wrap;
	}

	.meta {
		margin: 0.25rem 0 0;
		font-size: 0.82rem;
		color: var(--text-secondary);
	}

	.invite-code {
		display: inline-block;
		padding: 0.25rem 0.6rem;
		border-radius: 8px;
		background: var(--bg-surface);
		border: 1px solid var(--border-strong);
		font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
		font-size: 1rem;
		font-weight: 700;
		letter-spacing: 0.08em;
		color: #c7d2fe;
	}

	.invite-actions {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.empty-text {
		margin: 0;
		font-size: 0.9rem;
		color: var(--text-secondary);
	}

	.hidden-form {
		display: none;
	}

	@media (max-width: 520px) {
		.inline-form {
			flex-direction: column;
			align-items: stretch;
		}
	}
</style>
