import { Form, Link } from '@inertiajs/react';

import { Button, Field, TextArea, TextInput, buttonClass } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { formatDate } from '../../lib/dates';
import type { Bookmark } from '../../types';

interface Props {
    bookmark: Bookmark;
    remind_on_days: number[];
}

export default function Show({ bookmark, remind_on_days }: Props) {
    const url = `/bookmarks/${bookmark.id}`;

    return (
        <AppLayout title={bookmark.title ?? bookmark.url}>
            <Link href="/bookmarks" className="text-sm text-muted hover:text-ink">
                ← 一覧に戻る
            </Link>

            <section className="flex flex-col gap-2">
                <h1 className="text-xl font-semibold break-words">{bookmark.title ?? bookmark.url}</h1>
                <a
                    href={bookmark.url}
                    target="_blank"
                    rel="noreferrer"
                    className="text-sm break-all text-muted underline underline-offset-4 hover:text-ink"
                >
                    {bookmark.url}
                </a>
                <p className="text-sm text-muted">
                    {formatDate(bookmark.created_at)} に保存
                    {bookmark.read_at ? ` ・ ${formatDate(bookmark.read_at)} に既読` : ' ・ 未読'}
                </p>
                {!bookmark.read_at && (
                    <p className="text-sm text-muted">
                        未読のままだと、{remind_on_days.map((day) => `${day}日後`).join('と')}
                        にメールでお知らせします。
                    </p>
                )}
            </section>

            <section className="rounded-lg border border-line bg-surface p-5">
                <Form action={url} method="patch" className="flex flex-col gap-4">
                    {({ errors, processing, isDirty }) => (
                        <>
                            <Field label="タイトル" htmlFor="title" error={errors.title}>
                                <TextInput id="title" name="title" defaultValue={bookmark.title ?? ''} />
                            </Field>

                            <Field label="メモ" htmlFor="note" error={errors.note}>
                                <TextArea id="note" name="note" rows={4} defaultValue={bookmark.note ?? ''} />
                            </Field>

                            <Field label="タグ" htmlFor="tags" error={errors.tags} hint="カンマ区切り">
                                <TextInput
                                    id="tags"
                                    name="tags"
                                    defaultValue={bookmark.tags?.map((tag) => tag.name).join(', ') ?? ''}
                                />
                            </Field>

                            <div>
                                <Button type="submit" disabled={processing || !isDirty}>
                                    保存する
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </section>

            <section className="flex flex-wrap items-center justify-between gap-3">
                <Link
                    href={`${url}/read`}
                    method={bookmark.read_at ? 'delete' : 'post'}
                    as="button"
                    className={`${buttonClass.secondary} cursor-pointer`}
                >
                    {bookmark.read_at ? '未読に戻す' : '既読にする'}
                </Link>

                <Link
                    href={url}
                    method="delete"
                    as="button"
                    onBefore={() => window.confirm('このブックマークを削除しますか？')}
                    className={`${buttonClass.danger} cursor-pointer`}
                >
                    削除する
                </Link>
            </section>
        </AppLayout>
    );
}
