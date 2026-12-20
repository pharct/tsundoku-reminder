import { Form, Link } from '@inertiajs/react';

import { Button, Field, TextInput } from '../../components/ui';
import GuestLayout from '../../layouts/GuestLayout';

export default function Login() {
    return (
        <GuestLayout title="ログイン">
            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Field label="メールアドレス" htmlFor="email" error={errors.email}>
                            <TextInput id="email" name="email" type="email" autoComplete="email" required autoFocus />
                        </Field>

                        <Field label="パスワード" htmlFor="password" error={errors.password}>
                            <TextInput
                                id="password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                            />
                        </Field>

                        <label className="flex items-center gap-2 text-sm">
                            <input type="checkbox" name="remember" value="1" />
                            ログイン状態を保持する
                        </label>

                        <Button type="submit" disabled={processing}>
                            ログイン
                        </Button>
                    </>
                )}
            </Form>

            <p className="text-sm text-muted">
                アカウントがない場合は
                <Link href="/register" className="ml-1 text-ink underline underline-offset-4">
                    登録
                </Link>
            </p>
        </GuestLayout>
    );
}
