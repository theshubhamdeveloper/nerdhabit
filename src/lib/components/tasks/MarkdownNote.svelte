<script lang="ts">
    import { untrack, tick, type Snippet } from 'svelte';
    import {
        GripVertical,
        Plus,
        ArrowUp,
        ArrowDown,
        Trash2,
        Heading,
        Quote,
        List,
        Type,
    } from '@lucide/svelte';
    import * as Menu from '#lib/components/ui/dropdown-menu/index.js';
    import { Button } from '#lib/components/ui/button/index.js';

    let {
        value = $bindable(''),
        checklist,
        focusChecklist,
    }: {
        value?: string;
        checklist?: Snippet;
        focusChecklist?: () => void;
    } = $props();
    let serial = 0;
    const formats = [
        { prefix: '', name: 'Text', icon: Type },
        {
            prefix: '# ',
            name: 'Heading',
            icon: Heading,
        },
        { prefix: '- ', name: 'Bullet', icon: List },
        { prefix: '> ', name: 'Quote', icon: Quote },
    ];

    function block(line: string) {
        const prefix = line.match(/^(#{1,3} |[-*] |> )/)?.[0] ?? '';
        return { id: ++serial, prefix, text: line.slice(prefix.length) };
    }

    let blocks = $state(untrack(() => value.split('\n').map(block)));
    let container: HTMLElement;
    let dragging: number | null = null;

    function sync() {
        value = blocks.map((b) => b.prefix + b.text).join('\n');
    }

    async function focus(id: number) {
        await tick();
        container.querySelector<HTMLTextAreaElement>('[data-note="' + id + '"]')?.focus();
    }

    function insert(index: number) {
        const next = block('');
        blocks.splice(index, 0, next);
        sync();
        void focus(next.id);
    }

    function move(from: number, to: number) {
        if (from === to || to < 0 || to >= blocks.length) return;
        const [item] = blocks.splice(from, 1);
        blocks.splice(to, 0, item);
        sync();
        void focus(item.id);
    }
</script>

<section bind:this={container} class="grid gap-1" aria-label="Notes">
    {#each blocks as b, i (b.id)}
        <div
            class="group flex items-start gap-1"
            role="group"
            aria-label={'Note block ' + (i + 1)}
            ondragover={(e) => e.preventDefault()}
            ondrop={(e) => {
                e.preventDefault();
                if (dragging !== null) move(dragging, i);
                dragging = null;
            }}
        >
            <Menu.Root>
                <Menu.Trigger
                    type="button"
                    draggable="true"
                    ondragstart={(e) => {
                        dragging = i;
                        e.dataTransfer?.setData('text/plain', String(i));
                    }}
                    ondragend={() => (dragging = null)}
                    class="cursor-grab rounded py-1 text-muted-foreground hover:bg-muted"
                    aria-label={'Block actions ' + (i + 1)}
                >
                    <GripVertical size={16} />
                </Menu.Trigger>
                <Menu.Content>
                    <Menu.Group>
                        <Menu.Item onclick={() => insert(i + 1)}>
                            <Plus />Add block
                        </Menu.Item>
                        {#if focusChecklist}
                            <Menu.Item
                                onclick={() => requestAnimationFrame(() => focusChecklist?.())}
                            >
                                <Plus />Add subtask
                            </Menu.Item>
                        {/if}
                        <Menu.Label>Block type</Menu.Label>
                        {#each formats as f}
                            <Menu.Item
                                onclick={() => {
                                    b.prefix = f.prefix;
                                    sync();
                                    void focus(b.id);
                                }}
                            >
                                <f.icon />{f.name}
                            </Menu.Item>
                        {/each}
                        <Menu.Separator />
                        <Menu.Item disabled={i === 0} onclick={() => move(i, i - 1)}>
                            <ArrowUp />
                            Move up
                        </Menu.Item>
                        <Menu.Item
                            disabled={i === blocks.length - 1}
                            onclick={() => move(i, i + 1)}
                        >
                            <ArrowDown />
                            Move down
                        </Menu.Item>
                        <Menu.Item
                            variant="destructive"
                            onclick={() => {
                                blocks.splice(i, 1);
                                if (!blocks.length) blocks.push(block(''));
                                sync();
                            }}
                        >
                            <Trash2 />
                            Delete block
                        </Menu.Item>
                    </Menu.Group>
                </Menu.Content>
            </Menu.Root>
            {#if /^[-*]/.test(b.prefix)}<span aria-hidden="true">•</span>{/if}
            <textarea
                rows="1"
                data-note={b.id}
                aria-label={'Note block ' + (i + 1)}
                placeholder="Write a note…"
                value={b.text}
                class={[
                    'min-w-0 flex-1 resize-y rounded-sm bg-transparent px-1 leading-6 [field-sizing:content]',
                    b.prefix.startsWith('#') && 'text-lg font-semibold',
                    b.prefix === '> ' && 'border-s-2 ps-3 italic',
                ]}
                oninput={(e) => {
                    b.text = e.currentTarget.value;
                    sync();
                }}
                onkeydown={(e) => {
                    if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
                        e.preventDefault();
                        const field = e.currentTarget;
                        const tail = b.text.slice(field.selectionEnd);
                        b.text = b.text.slice(0, field.selectionStart);
                        insert(i + 1);
                        blocks[i + 1].text = tail;
                        sync();
                    }
                }}></textarea>
        </div>
    {/each}
    {@render checklist?.()}
</section>
