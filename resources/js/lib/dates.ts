// A fixed locale and time zone keep the server-rendered and browser-rendered text identical...
const dateFormat = new Intl.DateTimeFormat('ja-JP', { dateStyle: 'medium', timeZone: 'Asia/Tokyo' });

export function formatDate(timestamp: string): string {
    return dateFormat.format(new Date(timestamp));
}
