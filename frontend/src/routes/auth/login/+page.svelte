<script lang="ts">
	import { resolve } from '$app/paths';
	import type { SubmitFunction } from '$app/forms';
	import { AuthSection, Button, FormField } from '#lib/components/index.js';
	import { validateEmail, validatePassword } from '#lib/utils/validation.js';
	import type { PageProps } from './$types';

	let { form }: PageProps = $props();

	let email = $state('');
	let password = $state('');
	let touched = $state({ email: false, password: false });
	let submitting = $state(false);
	let clientNotice = $state<{ type: 'info' | 'error'; text: string } | null>(null);

	const emailError = $derived(validateEmail(email));
	const passwordError = $derived(validatePassword(password));
	const isValid = $derived(!emailError && !passwordError);

	const displayEmailError = $derived(
		touched.email ? emailError : form && 'errors' in form ? (form.errors?.email ?? '') : ''
	);
	const displayPasswordError = $derived(
		touched.password ? passwordError : form && 'errors' in form ? (form.errors?.password ?? '') : ''
	);
	const activeNotice = $derived(clientNotice ?? form?.notice ?? null);

	const handleEnhance: SubmitFunction = ({ cancel }) => {
		touched = { email: true, password: true };

		if (!isValid) {
			cancel();
			clientNotice = { type: 'error', text: 'Vui lòng kiểm tra lại thông tin đăng nhập.' };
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
	<title>Đăng nhập</title>
</svelte:head>

<AuthSection
	title="Đăng nhập"
	subtitle="Nhập email và mật khẩu để tiếp tục."
	notice={activeNotice}
	enhanceFn={handleEnhance}
>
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
		placeholder="Nhập mật khẩu"
		autocomplete="current-password"
		passwordToggle
		bind:value={password}
		error={displayPasswordError}
		showError={Boolean(displayPasswordError)}
		onblur={() => (touched.password = true)}
	/>

	{#snippet actions()}
		<Button type="submit" fullWidth loading={submitting}>
			{submitting ? 'Đang xử lý...' : 'Đăng nhập'}
		</Button>
	{/snippet}

	{#snippet footer()}
		Chưa có tài khoản? <a href={resolve('/auth/register')}>Đăng ký</a>
	{/snippet}
</AuthSection>
