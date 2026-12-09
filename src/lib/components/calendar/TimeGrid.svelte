<script lang="ts">
    import { parseDate } from '@internationalized/date';
    import { now } from '#lib/clock.js';
    import { localToday } from './schedule';
    import { onMount } from 'svelte';
    import { blocksForDay, clockTime, dateLabel, type ScheduleEvent, type Slot } from './schedule';
    let {
        days,
        events,
        onopen,
        oncreate,
        onresize,
        today,
    }: {
        days: string[];
        events: ScheduleEvent[];
        onopen: (id: number) => void;
        oncreate: (slot: Slot) => void;
        onresize: (id: number, duration: number) => void;
        today: string;
    } = $props();
    let viewport: HTMLDivElement;
    const hours = Array.from({ length: 24 }, (_, i) => i);
    const columns = $derived(
        days.map((date) => ({
            date,
            blocks: blocksForDay(events, date),
            allDay: events.filter(
                (e) =>
                    e.start === null &&
                    e.date <= date &&
                    parseDate(date).compare(parseDate(e.date)) <
                        Math.ceil((e.duration ?? 1) / 1440),
            ),
        })),
    );
    const minute = $derived($now.getHours() * 60 + $now.getMinutes());
    const liveDate = $derived.by(() => {
        $now;
        return localToday().toString();
    });
    const showNow = $derived(days.includes(liveDate));
    const hourHeight = 54;
    onMount(() => {
        const first = columns.flatMap((col) => col.blocks.map((b) => b.from));
        viewport.scrollTop =
            (showNow
                ? Math.max(0, minute / 60 - 2)
                : Math.max(0, Math.min(8, ...first.map((n) => Math.floor(n / 60) - 1)))) *
            hourHeight;
    });
    type Gesture = {
        pointer: number;
        date: string;
        column: HTMLElement;
        anchor: number;
        current: number;
        id?: number;
        offset: number;
    };
    let gesture = $state<Gesture | null>(null);
    function gridMinute(y: number, column: HTMLElement) {
        return Math.max(
            0,
            Math.min(
                1440,
                Math.round(((y - column.getBoundingClientRect().top) / hourHeight) * 4) * 15,
            ),
        );
    }
    function begin(e: PointerEvent, date: string, event?: ScheduleEvent, from = 0, to = 1440) {
        if (e.button !== 0 || !e.isPrimary) return;
        const el = e.currentTarget as HTMLElement;
        if (
            event &&
            (el.getBoundingClientRect().bottom - e.clientY > 9 ||
                (to - from !== (event.duration ?? 30) && to === 1440))
        )
            return;
        const column = el.closest<HTMLElement>('[data-day]')!;
        const anchor = event ? from : Math.min(1425, gridMinute(e.clientY, column));
        gesture = {
            pointer: e.pointerId,
            date,
            column,
            anchor,
            current: event ? to : anchor,
            id: event?.id,
            offset: event ? (event.duration ?? 30) - (to - from) : 0,
        };
        el.setPointerCapture(e.pointerId);
    }
    function track(e: PointerEvent) {
        if (!gesture || gesture.pointer !== e.pointerId) return;
        gesture.current = gridMinute(e.clientY, gesture.column);
    }
    const range = $derived.by(() => {
        if (!gesture) return null;
        const { anchor, current, id } = gesture;
        const start = id ? anchor : Math.min(anchor, current);
        const end = id
            ? Math.max(start + 1, current)
            : Math.min(1440, Math.max(anchor, current, start + 15));
        return { start, end };
    });
    let suppressOpen = false;
    function finish(e: PointerEvent) {
        if (!gesture || gesture.pointer !== e.pointerId || !range) return;
        const { id, date, offset } = gesture;
        const { start, end } = range;
        gesture = null;
        if (id !== undefined) {
            suppressOpen = true;
            onresize(id, offset + end - start);
            setTimeout(() => (suppressOpen = false), 0);
        } else oncreate({ date, start, duration: end - start });
    }
</script>

<svelte:window
    onpointermove={track}
    onpointerup={finish}
    onpointercancel={() => (gesture = null)}
    onkeydown={(e) => {
        if (e.key === 'Escape') gesture = null;
    }}
/>
<div
    class="flex min-h-0 flex-1 flex-col min-w-0 overflow-hidden border bg-card [--gutter:4rem] max-sm:[--gutter:3.4rem]"
    style:--days={days.length}
    style:--hour={hourHeight + 'px'}
>
    <div
        class="grid grid-cols-[var(--gutter)_repeat(var(--days),minmax(0,1fr))] text-center text-xs [&>b]:py-2"
    >
        <span></span>
        {#each columns as col}<b class:text-primary={col.date === today}>
                {dateLabel(col.date, { weekday: 'short', day: 'numeric' })}
            </b>{/each}
    </div>
    <div
        class="grid grid-cols-[var(--gutter)_repeat(var(--days),minmax(0,1fr))] max-h-28 overflow-y-auto border-y text-xs [&>small]:self-center [&>small]:text-right [&>small]:pr-2 [&>div]:border-l [&>div]:p-1"
    >
        <small>All day</small>
        {#each columns as col}
            <div class="group">
                {#each col.allDay as event (event.id)}<button
                        class="block w-full truncate rounded border-l-[3px] border-l-(--ink) bg-[color-mix(in_srgb,var(--ink)_18%,var(--card))] px-1 text-left text-xs"
                        style:--ink={event.color ?? 'var(--primary)'}
                        onclick={() => onopen(event.id)}
                    >
                        {event.title}
                    </button>{/each}
                <button
                    class="w-full text-muted-foreground opacity-0 focus-visible:opacity-100 group-hover:opacity-100 max-sm:opacity-50"
                    aria-label={'Add all-day task on ' + col.date}
                    onclick={() => oncreate({ date: col.date, start: null })}
                >
                    +
                </button>
            </div>
        {/each}
    </div>
    <div
        class="min-h-0 flex-1 overflow-auto overscroll-contain [scrollbar-width:thin]"
        bind:this={viewport}
    >
        <div class="grid grid-cols-[var(--gutter)_repeat(var(--days),minmax(0,1fr))] relative">
            <div
                class="text-right text-[.66rem] tabular-nums text-muted-foreground [&>small]:block [&>small]:h-(--hour) [&>small]:pr-2"
            >
                {#each hours as hour}<small>{clockTime(hour * 60)}</small>{/each}
            </div>
            {#each columns as col (col.date)}
                <div
                    data-day={col.date}
                    class={['relative border-l', col.date === liveDate && 'bg-primary/5']}
                >
                    {#each hours as hour}
                        <button
                            class="block h-(--hour) w-full cursor-crosshair select-none border-t border-border/75 bg-[linear-gradient(to_bottom,transparent_49%,var(--border)_50%,transparent_51%)] hover:bg-primary/10"
                            aria-label={'Schedule on ' + col.date + ' at ' + clockTime(hour * 60)}
                            onpointerdown={(e) => begin(e, col.date)}
                            onclick={(e) => {
                                if (e.detail === 0) oncreate({ date: col.date, start: hour * 60 });
                            }}
                        ></button>
                    {/each}
                    {#each col.blocks as block (block.event.id)}
                        <button
                            class="absolute flex min-h-[5px] flex-col items-start overflow-hidden rounded border-l-[3px] border-l-(--ink) bg-[color-mix(in_srgb,var(--ink)_20%,var(--card))] px-1 text-left text-xs [&>strong]:font-semibold"
                            style:--ink={block.event.color ?? 'var(--primary)'}
                            style:top={(block.from / 1440) * 100 + '%'}
                            style:height={((block.to - block.from) / 1440) * 100 + '%'}
                            style:left={(block.lane / block.lanes) * 100 + '%'}
                            style:width={'calc(' + 100 / block.lanes + '% - 2px)'}
                            onpointerdown={(e) =>
                                begin(e, col.date, block.event, block.from, block.to)}
                            onclick={() => {
                                if (!suppressOpen) onopen(block.event.id);
                            }}
                            title={block.event.title +
                                ' · ' +
                                clockTime(block.from) +
                                ' – ' +
                                clockTime(block.to)}
                        >
                            <strong>{block.event.title}</strong><small>
                                {clockTime(block.from)} – {clockTime(block.to)}
                            </small><span
                                aria-hidden="true"
                                class="absolute inset-x-0 bottom-0 h-2 cursor-ns-resize"
                            ></span>
                        </button>
                    {/each}
                    {#if gesture?.date === col.date && range}<div
                            class="pointer-events-none absolute inset-x-0 rounded border border-primary bg-primary/25 px-1 text-xs"
                            style:top={(range.start / 1440) * 100 + '%'}
                            style:height={((range.end - range.start) / 1440) * 100 + '%'}
                        >
                            {clockTime(range.start)} – {clockTime(range.end)}
                        </div>{/if}
                </div>
            {/each}
            {#if showNow}
                <div
                    aria-label={'Current time ' + clockTime(minute)}
                    class="pointer-events-none absolute inset-x-0 z-10"
                    style:top={(minute / 1440) * 100 + '%'}
                >
                    <span
                        class="absolute left-1 -translate-y-1/2 rounded-full bg-red-500 px-1 text-[.62rem] font-bold text-white"
                    >
                        {clockTime(minute)}
                    </span>
                    <div
                        class="absolute inset-x-0 ml-(--gutter) h-px bg-red-500/30 before:absolute before:left-0 before:size-2 before:-translate-y-1/2 before:rounded-full before:bg-red-500"
                    >
                        <div
                            class="absolute h-0.5 bg-red-500"
                            style:left={(days.indexOf(liveDate) / days.length) * 100 + '%'}
                            style:width={100 / days.length + '%'}
                        ></div>
                    </div>
                </div>
            {/if}
        </div>
    </div>
</div>
