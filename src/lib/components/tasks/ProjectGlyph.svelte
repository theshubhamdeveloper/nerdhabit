<script lang="ts">
    import { projectIcon } from './project-icons';
    let { icon }: { icon?: string } = $props();
    const Icon = $derived(projectIcon(icon));
</script>

{#if icon?.startsWith('emoji:')}<span aria-hidden="true" class="shrink-0 text-base leading-none">
        {icon.slice(6)}
    </span>{:else}<Icon size={16} />{/if}
