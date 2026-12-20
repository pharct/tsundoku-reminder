import { Form, Link, usePoll } from '@inertiajs/react';
import { useEffect } from 'react';

import { Button, Field, TextInput, buttonClass } from '../../components/ui';
import AppLayout from '../../layouts/AppLayout';
import { formatDate } from '../../lib/dates';
import type { Bookmark, Tag } from '../../types';

type Status = 'unread' | 'read' | 'all';

interface Filters {
    status: Status;
    tag: number | null;
}

interface Props {
    bookmarks: Bookmark[];
    tags: Tag[];
    filters: Filters;
}

const statuses: { value: Status; label: string }[] = [
    { value: 'unread', label: '未読' },
    { value: 'read', label: '既読' },
    { value: 'all', label: 'すべて' },
];

function listUrl(filters: Filters): string {
    const query = new URLSearchParams({ status: filters.status });

    if (filters.tag !== null) {
        query.set('tag', String(filters.tag));
    }

    return `/bookmarks?${query.toString()}`;
}

// The title arrives from a queued job a moment after saving, so a fresh bookmark is worth re-checking.
function isWaitingForTitle(bookmark: Bookmark): boolean {
    return bookmark.title === null && Date.now() - Date.parse(bookmark.created_at) < 60_000;
}

export default function Index({ bookmarks, tags, filters }: Props) {
    const { start, stop } = usePoll(2000, { only: ['bookmarks'] }, { autoStart: false });
    const waiting = bookmarks.some(isWaitingForTitle);

    useEffect(() => {
        if (!waiting) {
            return;
        }

        start();

        return stop;
    }, [waiting, start, stop]);

    return (
        <AppLayout title="積読一覧">
            <section className="rounded-lg border border-line bg-surface p-5">
                <Form action="/bookmarks" method="post" resetOnSuccess className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <Field label="URL" htmlFor="url" error={errors.url}>
                                <TextInput
                                    id="url"
                                    name="url"
                                    type="url"
                                    placeholder="https://example.com/article"
                                    required
                                />
                            </Field>

                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label="メモ" htmlFor="note" error={errors.note}>
                                    <TextInput id="note" name="note" placeholder="なぜ読みたいか" />
                                </Field>

                                <Field label="タグ" htmlFor="tags" error={errors.tags} hint="カンマ区切り">
                                    <TextInput id="tags" name="tags" placeholder="rust, laravel" />
                                </Field>
                            </div>

                            <div>
                                <Button type="submit" disabled={processing}>
                                    積む
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </section>

            <nav aria-label="絞り込み" className="flex flex-col gap-3 text-sm">
                <div className="flex gap-1">
                    {statuses.map(({ value, label }) => (
                        <Link
                            key={value}
                            href={listUrl({ ...filters, status: value })}
                            aria-current={filters.status === value ? 'page' : undefined}
                            className={
                                filters.status === value
                                    ? 'rounded-md bg-ink px-3 py-1 text-canvas'
                                    : 'rounded-md px-3 py-1 text-muted hover:text-ink'
                            }
                        >
                            {label}
                        </Link>
                    ))}
                </div>

                {tags.length > 0 && (
                    <div className="flex flex-wrap items-center gap-2">
                        <span className="text-muted">タグ:</span>
                        {tags.map((tag) => (
                            <TagLink key={tag.id} tag={tag} filters={filters} />
                        ))}
                    </div>
                )}
            </nav>

            {bookmarks.length === 0 ? (
                <p className="py-10 text-center text-sm text-muted">該当するブックマークはありません。</p>
            ) : (
                <ul className="flex flex-col gap-3">
                    {bookmarks.map((bookmark) => (
                        <li
                            key={bookmark.id}
                            className="flex flex-col gap-2 rounded-lg border border-line bg-surface p-4 sm:flex-row sm:items-start sm:justify-between sm:gap-4"
                        >
                            <div className="flex min-w-0 flex-col gap-1">
                                <Link href={`/bookmarks/${bookmark.id}`} className="font-medium hover:underline">
                                    {bookmark.title ?? bookmark.url}
                                </Link>
                                <a
                                    href={bookmark.url}
                                    target="_blank"
                                    rel="noreferrer"
                                    className="truncate text-xs text-muted hover:underline"
                                >
                                    {bookmark.url}
                                </a>
                                {bookmark.note && <p className="text-sm text-muted">{bookmark.note}</p>}
                                {isWaitingForTitle(bookmark) && (
                                    <p role="status" className="text-xs text-muted">
                                        タイトルを取得しています…
                                    </p>
                                )}
                                <div className="flex flex-wrap items-center gap-2 text-xs text-muted">
                                    <span>{formatDate(bookmark.created_at)} に保存</span>
                                    {bookmark.tags?.map((tag) => (
                                        <TagLink key={tag.id} tag={tag} filters={filters} />
                                    ))}
                                </div>
                            </div>

                            <Link
                                href={`/bookmarks/${bookmark.id}/read`}
                                method={bookmark.read_at ? 'delete' : 'post'}
                                as="button"
                                preserveScroll
                                className={`${buttonClass.secondary} shrink-0 cursor-pointer`}
                            >
                                {bookmark.read_at ? '未読に戻す' : '既読にする'}
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}

function TagLink({ tag, filters }: { tag: Tag; filters: Filters }) {
    const selected = filters.tag === tag.id;

    return (
        <Link
            href={listUrl({ ...filters, tag: selected ? null : tag.id })}
            aria-pressed={selected}
            className={
                selected
                    ? 'rounded-full border border-ink bg-ink px-2 py-0.5 text-xs text-canvas'
                    : 'rounded-full border border-line px-2 py-0.5 text-xs text-muted hover:border-ink hover:text-ink'
            }
        >
            {tag.name}
        </Link>
    );
}
