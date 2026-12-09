<script lang="ts">
    import { onMount } from 'svelte';
    import type TagsIcon from '@lucide/svelte/icons/tags';
    import { Button } from '#lib/components/ui/button/index.js';
    import * as Popover from '#lib/components/ui/popover/index.js';
    import { projectIcons, projectIcon } from './project-icons';

    let {
        storageKey,
        label,
        fallback,
        color,
    }: {
        storageKey: string;
        label: string;
        fallback: typeof TagsIcon;
        color?: string;
    } = $props();
    let choice = $state<string | null>(null);
    let open = $state(false);
    const Icon = $derived(choice ? projectIcon(choice) : fallback);

    onMount(() => {
        choice = localStorage.getItem(storageKey);
    });
    function choose(value: string | null) {
        if (value) localStorage.setItem(storageKey, value);
        else localStorage.removeItem(storageKey);
        choice = value;
        open = false;
    }
</script>

<Popover.Root bind:open>
    <Popover.Trigger
        aria-label={'Change icon for ' + label}
        title={'Change icon for ' + label}
        class="rounded-md p-1 hover:bg-muted"
    >
        <Icon size={16} {color} />
    </Popover.Trigger>
    <Popover.Content align="start" class="w-auto">
        <div class="grid grid-cols-4 gap-1">
            {#each Object.entries(projectIcons) as [key, Glyph]}
                <Button
                    size="icon-sm"
                    variant={choice === key ? 'secondary' : 'ghost'}
                    aria-label={key}
                    title={key}
                    aria-pressed={choice === key}
                    onclick={() => choose(key)}
                >
                    <Glyph />
                </Button>
            {/each}
        </div>
        <Button variant="ghost" size="sm" onclick={() => choose(null)}>Use default icon</Button>
    </Popover.Content>
</Popover.Root>
