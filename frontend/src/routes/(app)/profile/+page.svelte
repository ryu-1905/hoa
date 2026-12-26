<script lang="ts">
	import { enhance, type SubmitFunction } from '$app/forms';
	import { Alert, Button, FormField, SectionCard } from '#lib/components/index.js';
	import {
		validateConfirmPassword,
		validateNickname,
		validatePassword
	} from '#lib/utils/validation.js';
	import type { PageProps } from './$types';

	let { data, form }: PageProps = $props();

	let nickname = $derived(data.user.nickname);
	let nicknameTouched = $state(false);
	let savingProfile = $state(false);
	let profileClientNotice = $state<{ type: 'error' | 'success'; text: string } | null>(null);

	let currentPassword = $state('');
	let newPassword = $state('');
	let confirmPassword = $state('');
	let passwordTouched = $state({
		currentPassword: false,
		newPassword: false,
		confirmPassword: false
	});
	let changingPassword = $state(false);
	let passwordClientNotice = $state<{ type: 'error' | 'success'; text: string } | null>(null);

	const nicknameError = $derived(validateNickname(nickname));
	const profileForm = $derived(form?.section === 'profile' ? form : null);
	const displayNicknameError = $derived(
		nicknameTouched
			? nicknameError
			: profileForm && 'errors' in profileForm
				? (profileForm.errors?.nickname ?? '')
				: ''
	);
	const profileNotice = $derived(profileClientNotice ?? profileForm?.notice ?? null);

	const currentPasswordError = $derived(currentPassword ? '' : 'Vui lòng nhập mật khẩu hiện tại.');
	const newPasswordError = $derived(validatePassword(newPassword));
	const confirmPasswordError = $derived(validateConfirmPassword(newPassword, confirmPassword));
	const passwordForm = $derived(form?.section === 'password' ? form : null);

	const displayCurrentPasswordError = $derived(
		passwordTouched.currentPassword
			? currentPasswordError
			: passwordForm && 'errors' in passwordForm
				? (passwordForm.errors?.currentPassword ?? '')
				: ''
	);
	const displayNewPasswordError = $derived(
		passwordTouched.newPassword
			? newPasswordError
			: passwordForm && 'errors' in passwordForm
				? (passwordForm.errors?.newPassword ?? '')
				: ''
	);
	const displayConfirmPasswordError = $derived(
		passwordTouched.confirmPassword
			? confirmPasswordError
			: passwordForm && 'errors' in passwordForm
				? (passwordForm.errors?.confirmPassword ?? '')
				: ''
	);
	const passwordNotice = $derived(passwordClientNotice ?? passwordForm?.notice ?? null);

	const handleProfileEnhance: SubmitFunction = ({ cancel }) => {
		nicknameTouched = true;
		if (nicknameError) {
			cancel();
			profileClientNotice = { type: 'error', text: 'Vui lòng kiểm tra lại biệt danh.' };
			return;
		}

		profileClientNotice = null;
		savingProfile = true;

		return async ({ update }) => {
			await update({ reset: false });
			savingProfile = false;
			nicknameTouched = false;
		};
	};

	const handlePasswordEnhance: SubmitFunction = ({ cancel }) => {
		passwordTouched = { currentPassword: true, newPassword: true, confirmPassword: true };
		if (currentPasswordError || newPasswordError || confirmPasswordError) {
			cancel();
			passwordClientNotice = {
				type: 'error',
				text: 'Vui lòng kiểm tra lại thông tin đổi mật khẩu.'
			};
			return;
		}

		passwordClientNotice = null;
		changingPassword = true;

		return async ({ result, update }) => {
			await update({ reset: false });
			changingPassword = false;
			if (result.type === 'success') {
				currentPassword = '';
				newPassword = '';
				confirmPassword = '';
				passwordTouched = {
					currentPassword: false,
					newPassword: false,
					confirmPassword: false
				};
			}
		};
	};
</script>

<svelte:head>
	<title>Hồ sơ cá nhân</title>
</svelte:head>

<div class="profile-stack">
	<SectionCard>
		<header class="card-header">
			<h1 id="profile-heading">Thông tin cá nhân</h1>
			<p>Cập nhật biệt danh hiển thị của bạn.</p>
		</header>

		{#if profileNotice}
			<div class="notice-wrap">
				<Alert variant={profileNotice.type}>{profileNotice.text}</Alert>
			</div>
		{/if}

		<form
			method="post"
			action="?/updateProfile"
			class="card-form"
			{@attach enhance(handleProfileEnhance)}
			novalidate
		>
			<FormField
				id="profile-email"
				name="email"
				type="email"
				label="Email"
				value={data.user.email}
				disabled
			/>

			<FormField
				id="profile-nickname"
				name="nickname"
				type="text"
				label="Biệt danh"
				placeholder="Ví dụ: hoa_dev"
				autocomplete="nickname"
				bind:value={nickname}
				error={displayNicknameError}
				showError={Boolean(displayNicknameError)}
				onblur={() => (nicknameTouched = true)}
			/>

			<div class="card-actions">
				<Button type="submit" loading={savingProfile}>
					{savingProfile ? 'Đang lưu...' : 'Lưu thay đổi'}
				</Button>
			</div>
		</form>
	</SectionCard>

	<SectionCard>
		<header class="card-header">
			<h2 id="password-heading">Đổi mật khẩu</h2>
			<p>Sau khi đổi mật khẩu, các thiết bị khác sẽ tự động đăng xuất.</p>
		</header>

		{#if passwordNotice}
			<div class="notice-wrap">
				<Alert variant={passwordNotice.type}>{passwordNotice.text}</Alert>
			</div>
		{/if}

		<form
			method="post"
			action="?/changePassword"
			class="card-form"
			{@attach enhance(handlePasswordEnhance)}
			novalidate
		>
			<FormField
				id="current-password"
				name="currentPassword"
				type="password"
				label="Mật khẩu hiện tại"
				placeholder="Nhập mật khẩu hiện tại"
				autocomplete="current-password"
				passwordToggle
				bind:value={currentPassword}
				error={displayCurrentPasswordError}
				showError={Boolean(displayCurrentPasswordError)}
				onblur={() => (passwordTouched.currentPassword = true)}
			/>

			<FormField
				id="new-password"
				name="newPassword"
				type="password"
				label="Mật khẩu mới"
				placeholder="Tối thiểu 6 ký tự"
				autocomplete="new-password"
				passwordToggle
				bind:value={newPassword}
				error={displayNewPasswordError}
				showError={Boolean(displayNewPasswordError)}
				onblur={() => (passwordTouched.newPassword = true)}
			/>

			<FormField
				id="confirm-new-password"
				name="confirmPassword"
				type="password"
				label="Xác nhận mật khẩu mới"
				placeholder="Nhập lại mật khẩu mới"
				autocomplete="new-password"
				passwordToggle
				bind:value={confirmPassword}
				error={displayConfirmPasswordError}
				showError={Boolean(displayConfirmPasswordError)}
				onblur={() => (passwordTouched.confirmPassword = true)}
			/>

			<div class="card-actions">
				<Button type="submit" variant="secondary" loading={changingPassword}>
					{changingPassword ? 'Đang cập nhật...' : 'Đổi mật khẩu'}
				</Button>
			</div>
		</form>
	</SectionCard>
</div>

<style>
	.profile-stack {
		width: 100%;
		max-width: 640px;
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}

	.card-header h1,
	.card-header h2 {
		margin: 0 0 0.35rem;
		font-size: 1.3rem;
		font-weight: 700;
		letter-spacing: -0.02em;
	}

	.card-header p {
		margin: 0;
		font-size: 0.92rem;
		color: var(--text-secondary);
		line-height: 1.5;
	}

	.notice-wrap {
		margin-top: 1.15rem;
	}

	.card-form {
		margin-top: 1.35rem;
		display: flex;
		flex-direction: column;
		gap: 1.05rem;
	}

	.card-actions {
		margin-top: 0.25rem;
		display: flex;
		justify-content: flex-end;
	}

	@media (max-width: 440px) {
		.card-actions :global(.btn) {
			width: 100%;
		}
	}
</style>
