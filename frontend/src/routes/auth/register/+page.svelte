<script lang="ts">
	import { resolve } from '$app/paths';
	import type { SubmitFunction } from '$app/forms';
	import { AuthSection, Button, FormField } from '#lib/components/index.js';
	import {
		validateConfirmPassword,
		validateEmail,
		validateNickname,
		validatePassword
	} from '#lib/utils/validation.js';
	import type { PageProps } from './$types';

	let { form }: PageProps = $props();

	let nickname = $state('');
	let email = $state('');
	let password = $state('');
	let confirmPassword = $state('');
	let touched = $state({ nickname: false, email: false, password: false, confirmPassword: false });
	let submitting = $state(false);
	let clientNotice = $state<{ type: 'info' | 'error'; text: string } | null>(null);

	const nicknameError = $derived(validateNickname(nickname));
	const emailError = $derived(validateEmail(email));
	const passwordError = $derived(validatePassword(password));
	const confirmPasswordError = $derived(validateConfirmPassword(password, confirmPassword));
	const isValid = $derived(
		!nicknameError && !emailError && !passwordError && !confirmPasswordError
	);

	const displayNicknameError = $derived(
		touched.nickname ? nicknameError : form && 'errors' in form ? (form.errors?.nickname ?? '') : ''
	);
	const displayEmailError = $derived(
		touched.email ? emailError : form && 'errors' in form ? (form.errors?.email ?? '') : ''
	);
	const displayPasswordError = $derived(
		touched.password ? passwordError : form && 'errors' in form ? (form.errors?.password ?? '') : ''
	);
	const displayConfirmPasswordError = $derived(
		touched.confirmPassword
			? confirmPasswordError
			: form && 'errors' in form
				? (form.errors?.confirmPassword ?? '')
				: ''
	);
	const activeNotice = $derived(clientNotice ?? form?.notice ?? null);

	const handleEnhance: SubmitFunction = ({ cancel }) => {
		touched = { nickname: true, email: true, password: true, confirmPassword: true };

		if (!isValid) {
			cancel();
			clientNotice = { type: 'error', text: 'Vui lòng kiểm tra lại thông tin đăng ký.' };
			return;
		}

		clientNotice = null;
		submitting = true;

		return async ({ update }) => {
			await update({ reset: false });
			submitting = false;
		};
	};
</script>

<svelte:head>
	<title>Đăng ký</title>
</svelte:head>

<AuthSection
	title="Tạo tài khoản"
	subtitle="Điền thông tin bên dưới để đăng ký tài khoản mới."
	notice={activeNotice}
	enhanceFn={handleEnhance}
>
	<FormField
		id="nickname"
		name="nickname"
		type="text"
		label="Biệt danh"
		placeholder="Ví dụ: hoa_dev"
		autocomplete="nickname"
		bind:value={nickname}
		error={displayNicknameError}
		showError={Boolean(displayNicknameError)}
		onblur={() => (touched.nickname = true)}
	/>

	<FormField
		id="email"
		name="email"
		type="email"
		label="Email"
		placeholder="you@example.com"
		autocomplete="email"
		bind:value={email}
		error={displayEmailError}
		showError={Boolean(displayEmailError)}
		onblur={() => (touched.email = true)}
	/>

	<FormField
		id="password"
		name="password"
		type="password"
		label="Mật khẩu"
		placeholder="Tối thiểu 6 ký tự"
		autocomplete="new-password"
		passwordToggle
		bind:value={password}
		error={displayPasswordError}
		showError={Boolean(displayPasswordError)}
		onblur={() => (touched.password = true)}
	/>

	<FormField
		id="confirm-password"
		name="confirmPassword"
		type="password"
		label="Xác nhận mật khẩu"
		placeholder="Nhập lại mật khẩu"
		autocomplete="new-password"
		passwordToggle
		bind:value={confirmPassword}
		error={displayConfirmPasswordError}
		showError={Boolean(displayConfirmPasswordError)}
		onblur={() => (touched.confirmPassword = true)}
	/>

	{#snippet actions()}
		<Button type="submit" fullWidth loading={submitting}>
			{submitting ? 'Đang xử lý...' : 'Đăng ký'}
		</Button>
	{/snippet}

	{#snippet footer()}
		Đã có tài khoản? <a href={resolve('/auth/login')}>Đăng nhập</a>
	{/snippet}
</AuthSection>
