<script lang="ts">
    import { Checkbox } from '#lib/components/ui/checkbox/index.js';
    let {
        checked = $bindable(false),
        priority = 'medium',
        label,
        onchange,
        disabled = false,
    }: {
        checked?: boolean;
        priority?: string;
        label: string;
        onchange?: (value: boolean) => void;
        disabled?: boolean;
    } = $props();
</script>

<Checkbox
    bind:checked
    {disabled}
    onCheckedChange={onchange}
    aria-label={label}
    title={priority + ' priority'}
    class="relative z-1 shrink-0 bg-transparent data-checked:bg-transparent dark:data-checked:bg-transparent data-checked:text-foreground"
    style={'border-color:' +
        (priority === 'high' ? 'var(--destructive)' : 'var(--priority-' + priority + ')')}
/>
