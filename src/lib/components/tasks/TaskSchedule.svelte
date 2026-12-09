<script lang="ts">
    import { parseDate, type DateValue } from '@internationalized/date';
    import { Button } from '#lib/components/ui/button/index.js';
    import { Input } from '#lib/components/ui/input/index.js';
    import { Switch } from '#lib/components/ui/switch/index.js';
    import { Toggle } from '#lib/components/ui/toggle/index.js';
    import * as Popover from '#lib/components/ui/popover/index.js';
    import CalendarDays from '@lucide/svelte/icons/calendar-days';
    import DatePicker from '../DatePicker.svelte';
    import * as InputGroup from '#lib/components/ui/input-group/index.js';
    import * as Field from '#lib/components/ui/field/index.js';
    import * as Menu from '#lib/components/ui/dropdown-menu/index.js';
    import { Check, ChevronDown } from '@lucide/svelte';
    import { clockTime, minuteOfDay, timeInput, localToday } from '../calendar/schedule';
    let {
        date = $bindable(),
        start = $bindable(''),
        duration = $bindable(),
        repeat = $bindable(''),
        compact = false,
    }: {
        date?: DateValue;
        start?: string;
        duration?: number;
        repeat?: string;
        compact?: boolean;
    } = $props();
    const custom = $derived(
        repeat.startsWith('{')
            ? (JSON.parse(repeat) as {
                  unit: string;
                  interval: number;
                  until?: string;
                  remaining?: number;
                  days?: number[];
              })
            : null,
    );
    function rule(patch: Record<string, unknown>) {
        repeat = JSON.stringify({
            unit: 'daily',
            interval: 1,
            ...custom,
            ...patch,
        });
        date ??= localToday();
    }
    const uid = $props.id();
    const repeatChoices = [
        { key: 'off', name: 'Never' },
        { key: 'daily', name: 'Daily' },
        { key: 'weekly', name: 'Weekly' },
        { key: 'monthly', name: 'Monthly' },
        { key: 'custom', name: 'Custom…' },
    ];
    const units = [
        { key: 'daily', name: 'Days' },
        { key: 'weekly', name: 'Weeks' },
        { key: 'monthly', name: 'Months' },
    ];
    const repeatKey = $derived(custom ? 'custom' : repeat || 'off');
    function chooseRepeat(key: string) {
        if (key === 'custom') {
            rule({});
            return;
        }
        repeat = key === 'off' ? '' : key;
        if (repeat) date ??= localToday();
    }
    let scheduling = $state(false);
    const from = $derived(date ? minuteOfDay(start) : null);
    const estimate = $derived(duration ?? (from === null ? null : 30));
    function toggleTime(enabled: boolean) {
        if (enabled) {
            date ??= localToday();
            start = '09:00';
            duration = 30;
        } else {
            duration = Math.max(1, Math.ceil(((from ?? 0) + (duration ?? 30)) / 1440)) * 1440;
            start = '';
        }
    }
    const endDate = $derived(
        date && from !== null
            ? date.add({ days: Math.floor((from + (estimate ?? 30)) / 1440) })
            : date?.add({ days: Math.max(0, Math.ceil((duration ?? 1) / 1440) - 1) }),
    );
    function changeEndDate(value: DateValue | undefined) {
        if (!value || !date) return;
        if (from === null) {
            duration = (value.compare(date) + 1) * 1440;
            return;
        }
        const endMinute = (from + (estimate ?? 30)) % 1440;
        duration = Math.max(1, value.compare(date) * 1440 + endMinute - from);
    }
    function setEnd(value: string) {
        const end = minuteOfDay(value);
        if (end !== null && from !== null && date && endDate) {
            const span = endDate.compare(date) * 1440 + end - from;
            duration = span > 0 ? span : span + 1440;
        }
    }
</script>

<Popover.Root bind:open={scheduling}>
    <Popover.Trigger>
        {#snippet child({ props })}
            <Button
                {...props}
                type="button"
                variant={scheduling ? 'secondary' : 'ghost'}
                size="sm"
                aria-label="Edit schedule"
            >
                <CalendarDays />
                {#if !compact || date}{date?.toString() ?? 'Schedule'}{/if}
                {from === null ? '' : clockTime(from)}
            </Button>
        {/snippet}
    </Popover.Trigger>
    <Popover.Content
        class="w-[22rem] max-w-[calc(100vw-2rem)] max-h-[min(36rem,80dvh)] overflow-y-auto"
        align="start"
    >
        <div class="flex items-center justify-between gap-2">
            <div role="group" aria-label="Quick dates" class="flex items-center gap-1">
                {#each ['Today', 'Tomorrow'] as label, i}
                    {@const day = localToday().add({ days: i })}
                    <Toggle
                        type="button"
                        size="sm"
                        pressed={date?.toString() === day.toString()}
                        onPressedChange={(on) => (date = on ? day : undefined)}
                    >
                        {label}
                    </Toggle>
                {/each}
            </div>
            <Button
                type="button"
                variant="destructive"
                size="sm"
                disabled={!date && !repeat && !start && !duration}
                onclick={() => {
                    date = undefined;
                    start = '';
                    duration = undefined;
                    repeat = '';
                    scheduling = false;
                }}
            >
                Clear
            </Button>
        </div>
        <fieldset class="grid gap-3 text-sm">
            <legend class="sr-only">Schedule</legend>
            <div class="flex items-center justify-between">
                <label for={uid + '-all-day'}>All day</label><Switch
                    id={uid + '-all-day'}
                    checked={!start}
                    onCheckedChange={(v) => toggleTime(!v)}
                />
            </div>
            <div class="flex flex-wrap items-center gap-2">
                <span class="mr-auto">Starts</span><DatePicker bind:value={date} />{#if start}<Input
                        class="w-28"
                        aria-label="Start time"
                        type="time"
                        required
                        bind:value={start}
                    />{/if}
            </div>
            {#if date}<div class="flex flex-wrap items-center gap-2">
                    <span class="mr-auto">Ends</span><DatePicker
                        label="End date"
                        bind:value={() => endDate, changeEndDate}
                        minValue={date}
                        clearable={false}
                    />{#if from !== null}<Input
                            class="w-28"
                            aria-label="End time"
                            type="time"
                            required
                            value={timeInput(from + (estimate ?? 30))}
                            onchange={(e) => setEnd(e.currentTarget.value)}
                        />{/if}
                </div>{/if}
            <Field.Field orientation="horizontal">
                <Field.FieldLabel for={uid + '-repeat'}>Repeat</Field.FieldLabel>
                <Menu.Root>
                    <Menu.Trigger
                        id={uid + '-repeat'}
                        class="flex items-center gap-2 rounded-md px-2 py-1 text-sm"
                        aria-label="Repeat"
                    >
                        {repeatChoices.find((choice) => choice.key === repeatKey)?.name}<ChevronDown
                            size={14}
                        />
                    </Menu.Trigger><Menu.Content>
                        <Menu.Group>
                            {#each repeatChoices as choice}
                                <Menu.Item onclick={() => chooseRepeat(choice.key)}>
                                    {choice.name}{#if repeatKey === choice.key}<Check
                                            class="ms-auto"
                                        />{/if}
                                </Menu.Item>
                            {/each}
                        </Menu.Group>
                    </Menu.Content>
                </Menu.Root>
            </Field.Field>
            {#if custom}
                <Field.FieldGroup class="gap-3">
                    <InputGroup.Root>
                        <InputGroup.Addon>
                            <label for={uid + '-interval'}>Every</label>
                        </InputGroup.Addon>
                        <InputGroup.Input
                            id={uid + '-interval'}
                            type="number"
                            min={1}
                            max={999}
                            step={1}
                            value={custom.interval}
                            onchange={(e) =>
                                rule({
                                    interval: Math.max(
                                        1,
                                        Math.min(
                                            999,
                                            Math.floor(Number(e.currentTarget.value) || 1),
                                        ),
                                    ),
                                })}
                        />
                        <InputGroup.Addon align="inline-end">
                            <Menu.Root>
                                <Menu.Trigger
                                    class="flex items-center gap-1 rounded px-1"
                                    aria-label="Repeat unit"
                                >
                                    {units.find((unit) => unit.key === custom?.unit)
                                        ?.name}<ChevronDown size={14} />
                                </Menu.Trigger><Menu.Content>
                                    <Menu.Group>
                                        {#each units as unit}
                                            <Menu.Item onclick={() => rule({ unit: unit.key })}>
                                                {unit.name}{#if custom.unit === unit.key}<Check
                                                        class="ms-auto"
                                                    />{/if}
                                            </Menu.Item>
                                        {/each}
                                    </Menu.Group>
                                </Menu.Content>
                            </Menu.Root>
                        </InputGroup.Addon>
                    </InputGroup.Root>
                    {#if custom.unit === 'weekly'}
                        <Field.FieldSet class="gap-2">
                            <Field.FieldLegend>Repeat on</Field.FieldLegend>
                            <div class="flex flex-wrap gap-1">
                                {#each ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'] as label, i}
                                    <Toggle
                                        type="button"
                                        size="sm"
                                        aria-label={label}
                                        pressed={custom.days?.includes(i) ?? false}
                                        onPressedChange={(on) =>
                                            rule({
                                                days: on
                                                    ? [...(custom?.days ?? []), i]
                                                    : (custom?.days ?? []).filter(
                                                          (day) => day !== i,
                                                      ),
                                            })}
                                    >
                                        {label}
                                    </Toggle>
                                {/each}
                            </div>
                        </Field.FieldSet>
                    {/if}
                    <InputGroup.Root>
                        <InputGroup.Addon>
                            <label for={uid + '-count'}>Occurrences</label>
                        </InputGroup.Addon>
                        <InputGroup.Input
                            id={uid + '-count'}
                            type="number"
                            min={1}
                            step={1}
                            placeholder="Unlimited"
                            value={custom.remaining ?? ''}
                            onchange={(e) =>
                                rule({
                                    remaining: e.currentTarget.value
                                        ? Math.max(1, Math.floor(Number(e.currentTarget.value)))
                                        : undefined,
                                })}
                        />
                    </InputGroup.Root>
                    <Field.Field
                        orientation="horizontal"
                        class="mt-2 flex-wrap justify-between gap-x-6 gap-y-2"
                    >
                        <Field.FieldTitle>Repeat until</Field.FieldTitle>
                        <DatePicker
                            label="Repeat until"
                            placeholder="No end date"
                            minValue={date}
                            bind:value={
                                () => (custom?.until ? parseDate(custom.until) : undefined),
                                (value) => rule({ until: value?.toString() })
                            }
                        />
                    </Field.Field>
                </Field.FieldGroup>
            {/if}
        </fieldset>
    </Popover.Content>
</Popover.Root>
