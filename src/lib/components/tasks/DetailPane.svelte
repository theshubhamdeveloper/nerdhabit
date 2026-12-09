<script lang="ts">
    import type { Snippet } from 'svelte';
    let { children }: { children: Snippet } = $props();
    let width = $state(384);
    let pane: HTMLElement;
    function resize(e: PointerEvent) {
        const grip = e.currentTarget as HTMLElement;
        if (grip.hasPointerCapture(e.pointerId))
            width = Math.min(
                window.innerWidth * 0.65,
                Math.max(280, pane.getBoundingClientRect().right - e.clientX),
            );
    }
</script>

<aside
    bind:this={pane}
    aria-label="Task details"
    class="relative min-h-0 shrink-0 border-s"
    style:width={'min(' + width + 'px,65%)'}
>
    <button
        aria-label="Resize task details"
        title="Resize task details"
        class="absolute inset-y-0 -start-1 z-10 w-2 touch-none cursor-col-resize hover:bg-primary/25 focus-visible:bg-primary/25"
        onpointerdown={(e) => e.currentTarget.setPointerCapture(e.pointerId)}
        onpointermove={resize}
        onkeydown={(e) => {
            if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
                e.preventDefault();
                width = Math.max(
                    280,
                    Math.min(window.innerWidth * 0.65, width + (e.key === 'ArrowLeft' ? 24 : -24)),
                );
            }
        }}
    ></button>
    <div class="flex h-full flex-col overflow-auto px-4 pb-2">
        {@render children()}
    </div>
</aside>
