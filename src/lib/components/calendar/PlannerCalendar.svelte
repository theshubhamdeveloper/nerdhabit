<script lang="ts">
    import { MediaQuery } from 'svelte/reactivity';
    import { parseDate, getLocalTimeZone, type DateValue } from '@internationalized/date';
    import ChevronLeft from '@lucide/svelte/icons/chevron-left';
    import ChevronRight from '@lucide/svelte/icons/chevron-right';
    import ChevronDown from '@lucide/svelte/icons/chevron-down';
    import Plus from '@lucide/svelte/icons/plus';
    import { Button } from '#lib/components/ui/button/index.js';
    import * as Calendar from '#lib/components/ui/calendar/index.js';
    import * as Popover from '#lib/components/ui/popover/index.js';
    import * as Tabs from '#lib/components/ui/tabs/index.js';
    import TimeGrid from './TimeGrid.svelte';
    import { dateLabel, localToday, clockTime, type ScheduleEvent, type Slot } from './schedule';
    let {
        events,
        onopen,
        oncreate,
        onresize,
        date = $bindable(localToday().toString()),
        mode = $bindable('Week'),
    }: {
        date?: string;
        mode?: string;
        events: ScheduleEvent[];
        onopen: (id: number) => void;
        oncreate: (slot: Slot) => void;
        onresize: (id: number, duration: number) => void;
    } = $props();
    const phone = new MediaQuery('(max-width: 650px)');
    let picking = $state(false);
    const anchor = $derived(parseDate(date));
    const current = localToday().toString();
    function startOfWeek(d: typeof anchor) {
        return d.subtract({
            days: (d.toDate(getLocalTimeZone()).getDay() + 6) % 7,
        });
    }
    const week = $derived(
        Array.from({ length: 7 }, (_, i) => startOfWeek(anchor).add({ days: i }).toString()),
    );
    const month = $derived.by(() => {
        const first = anchor.set({ day: 1 }),
            start = startOfWeek(first);
        const length = first.calendar.getDaysInMonth(first);
        const count = Math.ceil((first.compare(start) + length) / 7) * 7;
        return Array.from({ length: count }, (_, i) => start.add({ days: i }).toString());
    });
    const byDate = $derived.by(() => {
        const groups = new Map<string, ScheduleEvent[]>();
        const first = parseDate(month[0]);
        const last = parseDate(month[month.length - 1]);
        for (const event of [...events].sort((a, b) => (a.start ?? -1) - (b.start ?? -1))) {
            const start = parseDate(event.date);
            const extraDays =
                event.start === null
                    ? Math.ceil((event.duration ?? 1) / 1440) - 1
                    : Math.floor((event.start + (event.duration ?? 30) - 1) / 1440);
            const end = start.add({ days: extraDays });
            for (
                let d = start.compare(first) < 0 ? first : start;
                d.compare(end) <= 0 && d.compare(last) <= 0;
                d = d.add({ days: 1 })
            ) {
                const key = d.toString();
                const group = groups.get(key) ?? [];
                group.push(event);
                groups.set(key, group);
            }
        }
        return groups;
    });
    function jump(n: number) {
        date = anchor
            .add(mode === 'Month' ? { months: n } : { days: n * (mode === 'Week' ? 7 : 1) })
            .toString();
    }
    function pick(day: DateValue | undefined) {
        if (day) {
            date = day.toString();
            picking = false;
        }
    }
</script>

<section aria-label="Schedule" class="flex min-h-0 flex-1 flex-col">
    <div class="mb-2 flex shrink-0 flex-wrap items-center gap-2 px-3 sm:px-5">
        <Popover.Root bind:open={picking}>
            <Popover.Trigger>
                {#snippet child({ props })}<button
                        {...props}
                        class="flex items-center gap-1.5 text-base font-semibold sm:text-xl"
                        aria-label={'Jump to date, ' + date}
                    >
                        {dateLabel(
                            date,
                            mode === 'Day'
                                ? { month: 'short', day: 'numeric', year: 'numeric' }
                                : { month: 'long', year: 'numeric' },
                        )}<ChevronDown size={15} />
                    </button>{/snippet}
            </Popover.Trigger><Popover.Content class="w-auto p-0" align="start">
                <Calendar.Calendar
                    type="single"
                    value={anchor}
                    onValueChange={pick}
                    captionLayout="dropdown"
                />
            </Popover.Content>
        </Popover.Root>
        <div class="ml-auto flex items-center">
            <Button
                variant="ghost"
                size="icon-sm"
                aria-label="Previous period"
                onclick={() => jump(-1)}
            >
                <ChevronLeft />
            </Button><Button
                variant="secondary"
                size="sm"
                onclick={() => (date = localToday().toString())}
            >
                Today
            </Button><Button
                variant="ghost"
                size="icon-sm"
                aria-label="Next period"
                onclick={() => jump(1)}
            >
                <ChevronRight />
            </Button>
        </div>
        <Tabs.Root bind:value={mode}>
            <Tabs.List aria-label="Calendar view">
                {#each ['Day', 'Week', 'Month'] as label}<Tabs.Trigger value={label}>
                        {label}
                    </Tabs.Trigger>{/each}
            </Tabs.List>
        </Tabs.Root>
    </div>
    {#if mode === 'Month'}
        <div
            class="min-h-0 flex-1 grid grid-cols-7 overflow-auto border bg-card [&>b]:py-2 [&>b]:text-center [&>b]:text-xs [&>b]:text-muted-foreground"
        >
            {#each week as d}<b>{dateLabel(d, { weekday: 'short' })}</b>{/each}
            {#each month as d (d)}
                {@const daily = byDate.get(d) ?? []}
                <div
                    class="group relative min-h-16 min-w-0 border-t border-l p-1 max-sm:min-h-14 max-sm:text-center"
                    class:text-muted-foreground={d.slice(0, 7) !== date.slice(0, 7)}
                    class:ring-primary={d === date}
                    class:ring-inset={d === date}
                    class:ring-1={d === date}
                >
                    <button
                        class="size-7 rounded-full text-xs"
                        class:bg-primary={d === current}
                        class:text-primary-foreground={d === current}
                        aria-label={dateLabel(d, { dateStyle: 'full' })}
                        onclick={() => {
                            date = d;
                            if (!phone.current) mode = 'Day';
                        }}
                    >
                        {Number(d.slice(-2))}
                    </button>
                    {#if !phone.current}
                        <button
                            class="float-right rounded p-1 opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
                            aria-label={'Schedule task on ' + d}
                            onclick={() => oncreate({ date: d, start: null })}
                        >
                            <Plus size={14} />
                        </button>
                        {#each daily as event (event.id)}<button
                                class="my-0.5 block w-full truncate rounded border-l-[3px] border-l-(--ink) bg-[color-mix(in_srgb,var(--ink)_16%,transparent)] px-1 text-left text-xs"
                                style:--ink={event.color ?? 'var(--primary)'}
                                onclick={() => onopen(event.id)}
                            >
                                {event.title}
                                {event.start !== null ? clockTime(event.start) : ''}
                            </button>{/each}
                    {:else if daily.length}<span
                            class="flex justify-center gap-0.5 [&>i]:size-1 [&>i]:rounded-full"
                            aria-label={daily.length + ' tasks'}
                        >
                            {#each daily.slice(0, 3) as event}<i
                                    style:background={event.color ?? 'var(--primary)'}
                                ></i>{/each}
                        </span>{/if}
                </div>
            {/each}
        </div>
        {#if phone.current}
            <div class="mt-3 flex items-center justify-between">
                <strong>
                    {dateLabel(date, { weekday: 'long', day: 'numeric', month: 'short' })}
                </strong><Button
                    size="icon-sm"
                    variant="ghost"
                    aria-label="Add task to selected day"
                    onclick={() => oncreate({ date, start: null })}
                >
                    <Plus />
                </Button>
            </div>
            {#each byDate.get(date) ?? [] as event}<button
                    class="block w-full border-b py-2 text-left [&>span]:inline-block [&>span]:min-w-20 [&>span]:text-sm [&>span]:text-muted-foreground"
                    onclick={() => onopen(event.id)}
                >
                    <span>
                        {event.start === null ? 'All day' : clockTime(event.start)}
                    </span>{event.title}
                </button>{:else}<p>No tasks scheduled.</p>{/each}
        {/if}
    {:else}
        {#if phone.current && mode === 'Week'}
            <div
                class="mb-3 grid grid-cols-7 [&_button]:grid [&_button]:justify-items-center [&_small]:text-muted-foreground [&_b]:grid [&_b]:size-8 [&_b]:place-items-center [&_b]:rounded-full [&_button[aria-pressed=true]_b]:bg-primary [&_button[aria-pressed=true]_b]:text-primary-foreground"
            >
                {#each week as d}<button
                        class:ring-primary={d === date}
                        class:ring-inset={d === date}
                        class:ring-1={d === date}
                        aria-pressed={d === date}
                        onclick={() => (date = d)}
                    >
                        <small>{dateLabel(d, { weekday: 'narrow' })}</small><b>
                            {Number(d.slice(-2))}
                        </b>
                    </button>{/each}
            </div>
        {/if}
        <TimeGrid
            days={mode === 'Day' || phone.current ? [date] : week}
            {events}
            {oncreate}
            {onresize}
            {onopen}
            today={current}
        />
    {/if}
</section>
