<script lang="ts">
    import { onMount } from 'svelte';
    import Palette from '@lucide/svelte/icons/palette';
    import Check from '@lucide/svelte/icons/check';
    import * as Menu from '#lib/components/ui/dropdown-menu/index.js';
    import { Button } from '#lib/components/ui/button/index.js';
    import { defaultTheme, isThemeId, themes, type ThemeId } from '#lib/themes.js';
    let active = $state<ThemeId>(defaultTheme);
    function apply(id: ThemeId) {
        active = id;
        document.documentElement.dataset.theme = id;
        localStorage.setItem('nerdhhabit-theme', id);
    }
    onMount(() => {
        const id = localStorage.getItem('nerdhhabit-theme');
        apply(isThemeId(id) ? id : defaultTheme);
    });
</script>

<Menu.Root>
    <Menu.Trigger>
        {#snippet child({ props })}<Button
                {...props}
                variant="ghost"
                size="icon"
                aria-label="Appearance"
            >
                <Palette />
            </Button>{/snippet}
    </Menu.Trigger>
    <Menu.Content side="top" align="end">
        <Menu.Group>
            <Menu.Label>Appearance</Menu.Label>
            {#each themes as theme (theme.id)}
                <Menu.Item onclick={() => apply(theme.id)}>
                    <span
                        class="inline-flex pr-1 [&>i]:-mr-0.5 [&>i]:size-3 [&>i]:rounded-full [&>i]:border"
                    >
                        {#each theme.swatches as swatch}<i style:background={swatch}></i>{/each}
                    </span>{theme.name}{#if active === theme.id}<Check />{/if}
                </Menu.Item>
            {/each}
        </Menu.Group>
    </Menu.Content>
</Menu.Root>
