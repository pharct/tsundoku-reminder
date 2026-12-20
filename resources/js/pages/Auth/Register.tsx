import { Form, Link } from '@inertiajs/react';

import { Button, Field, TextInput } from '../../components/ui';
import GuestLayout from '../../layouts/GuestLayout';

export default function Register() {
    return (
        <GuestLayout title="アカウント登録">
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="名前" htmlFor="name" error={errors.name}>
                            <TextInput id="name" name="name" autoComplete="name" required autoFocus />
                        </Field>

                        <Field label="メールアドレス" htmlFor="email" error={errors.email}>
                            <TextInput id="email" name="email" type="email" autoComplete="email" required />
                        </Field>

                        <Field label="パスワード" htmlFor="password" error={errors.password} hint="8文字以上">
                            <TextInput
                                id="password"
                                name="password"
                                type="password"
                                autoComplete="new-password"
                                required
                            />
                        </Field>

                        <Field label="パスワード（確認）" htmlFor="password_confirmation">
                            <TextInput
                                id="password_confirmation"
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                required
                            />
                        </Field>

                        <Button type="submit" disabled={processing}>
                            登録する
                        </Button>
                    </>
                )}
            </Form>

            <p className="text-sm text-muted">
                登録済みの場合は
                <Link href="/login" className="ml-1 text-ink underline underline-offset-4">
                    ログイン
                </Link>
            </p>
        </GuestLayout>
    );
}
