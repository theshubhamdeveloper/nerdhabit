<script lang="ts">
    import { Flag, Check } from '@lucide/svelte';
    import * as Menu from '#lib/components/ui/dropdown-menu/index.js';
    import { Toggle } from '#lib/components/ui/toggle/index.js';

    let { inline = false, value = $bindable('medium') }: { value?: string; inline?: boolean } =
        $props();

    function ink(level: string) {
        if (level === 'none') return 'var(--muted-foreground)';
        return level === 'high' ? 'var(--destructive)' : 'var(--priority-' + level + ')';
    }
</script>

{#if inline}
    <div class="flex gap-1">
        {#each ['high', 'medium', 'low', 'none'] as level}
            <Toggle
                aria-label={level + ' priority'}
                title={level + ' priority'}
                pressed={value === level}
                onPressedChange={(on) => {
                    if (on) value = level;
                }}
            >
                <Flag
                    color={ink(level)}
                    fill={value === level && level !== 'none' ? ink(level) : 'none'}
                />
            </Toggle>
        {/each}
    </div>
{:else}
    <Menu.Root>
        <Menu.Trigger
            type="button"
            class="rounded-lg p-2"
            style={'color:' +
                ink(value) +
                ';background:color-mix(in srgb,' +
                ink(value) +
                ' 15%,transparent)'}
            aria-label={value + ' priority'}
        >
            <Flag size={16} fill={value === 'none' ? 'none' : 'currentColor'} />
        </Menu.Trigger>
        <Menu.Content>
            <Menu.Group>
                <Menu.Label>Priority</Menu.Label>
                {#each ['high', 'medium', 'low', 'none'] as level}
                    <Menu.Item onclick={() => (value = level)} class="capitalize">
                        <Flag
                            color={ink(level)}
                            fill={level === 'none' ? 'none' : ink(level)}
                        />{level}
                        {#if level === value}
                            <Check />
                        {/if}
                    </Menu.Item>
                {/each}
            </Menu.Group>
        </Menu.Content>
    </Menu.Root>
{/if}
