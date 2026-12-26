import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import {
	getFormString,
	validateConfirmPassword,
	validateEmail,
	validateNickname,
	validatePassword
} from './validation.ts';

void describe('validation helpers', () => {
	void it('validates nickname', () => {
		assert.equal(validateNickname(''), 'Vui lòng nhập biệt danh.');
		assert.equal(validateNickname('   '), 'Vui lòng nhập biệt danh.');
		assert.equal(validateNickname('a'), 'Biệt danh cần ít nhất 2 ký tự.');
		assert.equal(validateNickname('hoa'), '');
	});

	void it('validates email', () => {
		assert.equal(validateEmail(''), 'Vui lòng nhập email.');
		assert.equal(validateEmail('invalid-email'), 'Email không đúng định dạng.');
		assert.equal(validateEmail('user@localhost'), 'Email không đúng định dạng.');
		assert.equal(validateEmail('  alice@example.com '), '');
	});

	void it('validates password and confirm password', () => {
		assert.equal(validatePassword(''), 'Vui lòng nhập mật khẩu.');
		assert.equal(validatePassword('12345'), 'Mật khẩu cần ít nhất 6 ký tự.');
		assert.equal(validatePassword('123456'), '');

		assert.equal(validateConfirmPassword('123456', ''), 'Vui lòng xác nhận mật khẩu.');
		assert.equal(validateConfirmPassword('123456', '654321'), 'Mật khẩu xác nhận không khớp.');
		assert.equal(validateConfirmPassword('123456', '123456'), '');
	});

	void it('extracts string values safely from FormData', () => {
		const fd = new FormData();
		fd.set('name', 'Sữa tươi');
		fd.set('file', new Blob(['x']), 'test.txt');

		assert.equal(getFormString(fd, 'name'), 'Sữa tươi');
		assert.equal(getFormString(fd, 'missing'), '');
		assert.equal(getFormString(fd, 'file'), '');
	});
});
