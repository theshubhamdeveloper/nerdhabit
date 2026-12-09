import { getLocalTimeZone, parseDate, today } from '@internationalized/date';

export type ScheduleEvent = {
    id: number;
    title: string;
    date: string;
    start: number | null;
    duration: number | null;
    color?: string;
};
export type Slot = { date: string; start: number | null; duration?: number };
export const localToday = () => today(getLocalTimeZone());
export function dateLabel(date: string, options: Intl.DateTimeFormatOptions) {
    return parseDate(date).toDate(getLocalTimeZone()).toLocaleDateString(undefined, options);
}
export function clockTime(minute: number) {
    const date = new Date(2000, 0, 1, 0, minute);
    return date.toLocaleTimeString(undefined, {
        hour: 'numeric',
        minute: '2-digit',
    });
}
export function timeInput(minute: number) {
    return [Math.floor(minute / 60) % 24, minute % 60]
        .map((n) => String(n).padStart(2, '0'))
        .join(':');
}
export function minuteOfDay(input: string) {
    if (!/^([01]\d|2[0-3]):[0-5]\d$/.test(input)) return null;
    return Number(input.slice(0, 2)) * 60 + Number(input.slice(3, 5));
}
type Block = {
    event: ScheduleEvent;
    from: number;
    to: number;
    lane: number;
    lanes: number;
};

// Split overnight blocks at midnight and share the available width within each overlap group.
export function blocksForDay(events: ScheduleEvent[], date: string): Block[] {
    const day = parseDate(date);
    const blocks: Block[] = [];
    for (const event of events) {
        if (event.start === null || event.date > date) continue;
        const start = event.start - day.compare(parseDate(event.date)) * 1440;
        const end = start + (event.duration ?? 30);
        if (end > 0)
            blocks.push({
                event,
                from: Math.max(0, start),
                to: Math.min(1440, end),
                lane: 0,
                lanes: 1,
            });
    }
    blocks.sort((a, b) => a.from - b.from || b.to - a.to || a.event.id - b.event.id);
    let group: Block[] = [];
    let ends: number[] = [];
    function finishGroup() {
        for (const block of group) block.lanes = ends.length;
        group = [];
        ends = [];
    }
    for (const block of blocks) {
        if (ends.every((end) => end <= block.from)) finishGroup();
        const available = ends.findIndex((end) => end <= block.from);
        block.lane = available < 0 ? ends.length : available;
        ends[block.lane] = block.to;
        group.push(block);
    }
    finishGroup();
    return blocks;
}
