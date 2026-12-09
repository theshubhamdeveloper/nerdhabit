<script lang="ts">
    import { MediaQuery } from 'svelte/reactivity';
    import type { Snippet } from 'svelte';
    import * as Drawer from '#lib/components/ui/drawer/index.js';
    import * as Sheet from '#lib/components/ui/sheet/index.js';
    import { Button } from '#lib/components/ui/button/index.js';
    import X from '@lucide/svelte/icons/x';

    let {
        open = $bindable(false),
        title,
        children,
    }: { open?: boolean; title: string; children: Snippet } = $props();
    const phone = new MediaQuery('(max-width: 650px)');
</script>

{#if phone.current}
    <Drawer.Root bind:open>
        <Drawer.Content class="max-h-[92dvh]">
            <Drawer.Header class="flex flex-row items-center justify-between">
                <Drawer.Title>{title}</Drawer.Title>
            </Drawer.Header>
            <div
                class="min-h-0 overflow-y-auto overscroll-contain px-5 pb-[max(1.5rem,env(safe-area-inset-bottom))]"
                data-vaul-no-drag
            >
                {@render children()}
            </div>
        </Drawer.Content>
    </Drawer.Root>
{:else}
    <Sheet.Root bind:open>
        <Sheet.Content side="right" class="sm:max-w-lg">
            <Sheet.Header>
                <Sheet.Title>{title}</Sheet.Title>
            </Sheet.Header>
            <div
                class="min-h-0 overflow-y-auto overscroll-contain px-5 pb-[max(1.5rem,env(safe-area-inset-bottom))]"
            >
                {@render children()}
            </div>
        </Sheet.Content>
    </Sheet.Root>
{/if}
