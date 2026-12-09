<script lang="ts">
    import * as Select from '#lib/components/ui/select/index.js';
    let {
        label,
        choices,
        value = $bindable(''),
    }: {
        label: string;
        choices: { key: string; name: string }[];
        value?: string;
    } = $props();

    const items = $derived(choices.map((c) => ({ value: c.key, label: c.name })));
</script>

<Select.Root type="single" {items} bind:value>
    <Select.Trigger size="sm" aria-label={label}>
        <Select.Value placeholder={label} />
    </Select.Trigger>
    <Select.Content>
        <Select.Group>
            <Select.Label>{label}</Select.Label>
            {#each items as item (item.value)}<Select.Item {...item}>
                    {item.label}
                </Select.Item>{/each}
        </Select.Group>
    </Select.Content>
</Select.Root>
