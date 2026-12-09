<script lang="ts">
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import { DateFormatter, getLocalTimeZone, type DateValue } from '@internationalized/date';
    import { Button } from '#lib/components/ui/button/index.js';
    import * as Calendar from '#lib/components/ui/calendar/index.js';
    import * as Popover from '#lib/components/ui/popover/index.js';

    let {
        value = $bindable<DateValue | undefined>(),
        label = 'Date',
        minValue,
        clearable = true,
        placeholder = 'No date',
    }: {
        value?: DateValue;
        minValue?: DateValue;
        clearable?: boolean;
        label?: string;
        placeholder?: string;
    } = $props();
    let open = $state(false);
    const fmt = new DateFormatter(Intl.DateTimeFormat().resolvedOptions().locale, {
        dateStyle: 'medium',
    });
</script>

<Popover.Root bind:open>
    <Popover.Trigger>
        {#snippet child({ props })}
            <Button
                {...props}
                variant="secondary"
                aria-label={label + ', ' + (value ? value.toString() : placeholder)}
            >
                {value ? fmt.format(value.toDate(getLocalTimeZone())) : placeholder}
                <ChevronDownIcon data-icon="inline-end" />
            </Button>
        {/snippet}
    </Popover.Trigger>
    <Popover.Content class="w-auto p-0" align="start">
        <Calendar.Calendar
            type="single"
            {value}
            {minValue}
            captionLayout="dropdown"
            onValueChange={(v) => {
                value = v;
                open = false;
            }}
        />
        {#if value && clearable}
            <div class="px-3 pb-2">
                <Button
                    variant="destructive"
                    size="sm"
                    onclick={() => {
                        value = undefined;
                        open = false;
                    }}
                >
                    Clear date
                </Button>
            </div>
        {/if}
    </Popover.Content>
</Popover.Root>
