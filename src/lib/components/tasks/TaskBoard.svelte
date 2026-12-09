<script lang="ts">
    import type TagsIcon from '@lucide/svelte/icons/tags';
    import { onDestroy, tick } from 'svelte';
    import { ArrowLeft, ArrowRight, ArrowUp, ArrowDown, Pencil, Trash2 } from '@lucide/svelte';
    import Plus from '@lucide/svelte/icons/plus';
    import More from '@lucide/svelte/icons/ellipsis';
    import GroupIcon from './GroupIcon.svelte';
    import TaskItem from './TaskItem.svelte';
    import { Button } from '#lib/components/ui/button/index.js';
    import { Input } from '#lib/components/ui/input/index.js';
    import * as Menu from '#lib/components/ui/dropdown-menu/index.js';
    import * as Item from '#lib/components/ui/item/index.js';
    import type { BoardStatus, Task_Serialize as Task } from '#lib/bindings.js';

    let {
        iconScope,
        groupingIcon,
        hideHeadings = false,
        bucket = (t: Task) => t.status,
        manualSort = true,
        manageTags = true,
        list = false,
        complete,
        reorder,
        tasks,
        statuses,
        open,
        create,
        move,
        saveStatus,
        removeStatus,
    }: {
        iconScope: string;
        groupingIcon?: typeof TagsIcon;
        hideHeadings?: boolean;
        bucket?: (t: Task) => string;
        manualSort?: boolean;
        manageTags?: boolean;
        list?: boolean;
        complete: (task: Task) => void;
        reorder: (key: string, before: string | null) => void;
        tasks: Task[];
        statuses: BoardStatus[];
        open: (task: Task) => void;
        create: (key: string) => void;
        move: (
            id: number,
            status: string,
            before: number | null,
            parent: number | null,
        ) => Promise<boolean>;
        saveStatus: (key: string | null, name: string) => Promise<boolean>;
        removeStatus: (key: string) => void;
    } = $props();
    let board: HTMLDivElement;
    let editing = $state<string | null>(null);
    let name = $state('');
    let nameInput = $state<HTMLInputElement | null>(null);
    let pending = $state(false);
    const completedTasks = $derived(tasks.filter((task) => task.completed));
    const columns = $derived(
        statuses
            .filter(
                (group) =>
                    group.key !== 'todo' ||
                    tasks.some((t) => !t.completed && bucket(t) === group.key),
            )
            .map((group) => {
                const items = tasks
                    .filter((t) => !t.completed && bucket(t) === group.key)
                    .sort((a, b) =>
                        manualSort ? a.board_position - b.board_position || a.id - b.id : 0,
                    );
                const ids = new Set(items.map((t) => t.id));
                const children = new Map<number | null, Task[]>();
                for (const task of items) {
                    const parent =
                        task.parent_id !== null && ids.has(task.parent_id) ? task.parent_id : null;
                    const siblings = children.get(parent);
                    if (siblings) siblings.push(task);
                    else children.set(parent, [task]);
                }
                const cards: { task: Task; depth: number }[] = [];
                function visit(parent: number | null, depth: number) {
                    for (const task of children.get(parent) ?? []) {
                        cards.push({ task, depth });
                        visit(task.id, depth + 1);
                    }
                }
                visit(null, 0);
                return { ...group, cards };
            }),
    );
    let movingGroup = $state('');
    function dropGroup(event: DragEvent, before: string | null) {
        event.preventDefault();
        if (before !== 'todo' && movingGroup && movingGroup !== before) {
            const target = event.currentTarget as HTMLElement;
            const rect = target.getBoundingClientRect();
            const after = list
                ? event.clientY > rect.top + rect.height / 2
                : event.clientX > rect.left + rect.width / 2;
            const next = after
                ? (statuses[statuses.findIndex((s) => s.key === before) + 1]?.key ?? null)
                : before;
            reorder(movingGroup, next);
        }
        movingGroup = '';
    }

    async function edit(key: string, label = '') {
        editing = key;
        name = label;
        await tick();
        nameInput?.focus();
    }

    async function save(e: SubmitEvent) {
        e.preventDefault();
        if (pending || !name.trim()) return;
        pending = true;
        try {
            if (await saveStatus(editing || null, name.trim())) editing = null;
        } finally {
            pending = false;
        }
    }

    let drag = $state<{ id: number; label: string; x: number; y: number } | null>(null);
    let target = $state<{
        key: string;
        before: number | null;
        parent: number | null;
    } | null>(null);
    let origin: {
        id: number;
        pointer: number;
        x: number;
        y: number;
        label: string;
    } | null = null;
    let frame = 0,
        suppressClick = false;

    function start(e: PointerEvent, task: Task) {
        if (e.button !== 0 || !e.isPrimary) return;

        origin = {
            id: task.id,
            pointer: e.pointerId,
            x: e.clientX,
            y: e.clientY,
            label: task.title,
        };
        (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    }

    function destination(x: number, y: number) {
        const lane = document.elementFromPoint(x, y)?.closest<HTMLElement>('[data-lane]');
        if (!lane || !board.contains(lane)) return null;
        const key = lane.dataset.lane!;
        const hit = document.elementFromPoint(x, y)?.closest<HTMLElement>('[data-card]');
        if (!hit) return { key, before: null, parent: null };
        const task = tasks.find((t) => t.id === Number(hit.dataset.card));
        if (!task || task.id === origin?.id) return null;
        const box = hit.getBoundingClientRect();
        const height = (y - box.top) / box.height;
        if (height > 0.25 && height < 0.75 && x > box.left + 36)
            return { key, before: null, parent: task.id };
        const parent = x < box.left + 20 ? null : task.parent_id;
        const next = Array.from(lane.querySelectorAll<HTMLElement>('[data-card]')).find((el) => {
            const sibling = tasks.find((t) => t.id === Number(el.dataset.card));
            return (
                sibling &&
                sibling.id !== origin?.id &&
                sibling.parent_id === parent &&
                y < el.getBoundingClientRect().top + el.offsetHeight / 2
            );
        });
        return { key, before: next ? Number(next.dataset.card) : null, parent };
    }

    function scrollEdges() {
        if (!drag) return;
        const box = board.getBoundingClientRect();
        const dx = drag.x < box.left + 45 ? -10 : drag.x > box.right - 45 ? 10 : 0;
        if (dx) board.scrollLeft += dx;
        if (drag.y < box.top + 45) board.scrollBy(0, -8);
        if (drag.y > box.bottom - 45) board.scrollBy(0, 8);
        target = destination(drag.x, drag.y);
        frame = requestAnimationFrame(scrollEdges);
    }

    function track(e: PointerEvent) {
        if (!origin || e.pointerId !== origin.pointer) return;
        if (!drag && Math.hypot(e.clientX - origin.x, e.clientY - origin.y) < 6) return;
        e.preventDefault();
        drag = { id: origin.id, label: origin.label, x: e.clientX, y: e.clientY };
        suppressClick = true;
        if (!frame) scrollEdges();
    }

    function clear() {
        cancelAnimationFrame(frame);
        frame = 0;
        origin = null;
        drag = null;
        target = null;
    }

    function finish(e: PointerEvent) {
        if (!origin || e.pointerId !== origin.pointer) return;
        const dest = drag && destination(e.clientX, e.clientY);
        if (dest) void move(origin.id, dest.key, dest.before, dest.parent);
        clear();
        setTimeout(() => (suppressClick = false), 0);
    }

    onDestroy(() => cancelAnimationFrame(frame));
</script>

<svelte:window
    onpointermove={track}
    onpointerup={finish}
    onpointercancel={() => {
        clear();
        suppressClick = false;
    }}
    onkeydown={(e) => {
        if (e.key === 'Escape') {
            clear();
            suppressClick = false;
            editing = null;
        }
    }}
/>
<div
    class={list
        ? 'flex min-h-0 flex-col gap-4 overflow-auto px-3 pb-4 sm:px-5'
        : 'flex h-full min-h-0 w-full items-start gap-3 overflow-auto overscroll-contain px-3 pb-4 sm:px-5'}
    bind:this={board}
>
    {#if columns.length === 0}
        <Button variant="ghost" onclick={() => create('todo')}><Plus />Add task</Button>
    {/if}
    {#each columns as column (column.key)}
        <section
            class={list
                ? 'rounded-xl bg-card px-2 py-1'
                : 'min-h-36 w-72 max-w-[85%] shrink-0 rounded-xl bg-muted/45 p-2'}
            aria-label={column.name}
            ondragover={(e) => e.preventDefault()}
            ondrop={(e) => dropGroup(e, column.key)}
            data-lane={column.key}
            class:border-primary={target?.key === column.key}
        >
            {#if !hideHeadings}<div
                    role="group"
                    aria-label={column.name + ' controls'}
                    draggable={manageTags && column.key !== 'todo'}
                    ondragstart={(e) => {
                        movingGroup = column.key;
                        e.dataTransfer?.setData('text/plain', column.key);
                    }}
                    ondragend={() => (movingGroup = '')}
                    class="cursor-grab flex items-center gap-2 pb-2 [&>small]:mr-auto [&>small]:text-muted-foreground [&>h2]:text-sm [&>h2]:font-semibold"
                >
                    {#if groupingIcon}
                        {#key iconScope + ':' + column.key}
                            <GroupIcon
                                storageKey={'nerdhabit.group-icon.' + iconScope + ':' + column.key}
                                label={column.name}
                                fallback={groupingIcon}
                                color={column.key === 'high'
                                    ? 'var(--destructive)'
                                    : column.key === 'medium'
                                      ? 'var(--priority-medium)'
                                      : column.key === 'low'
                                        ? 'var(--priority-low)'
                                        : undefined}
                            />
                        {/key}
                    {/if}
                    <h2 class="cursor-grab">
                        {column.name}
                    </h2>
                    <small>{column.cards.length}</small>
                    <Button
                        variant="ghost"
                        size="icon-sm"
                        aria-label={'Add task to ' + column.name}
                        onclick={() => create(column.key)}
                    >
                        <Plus />
                    </Button>
                    {#if manageTags && column.key !== 'todo'}<Menu.Root>
                            <Menu.Trigger>
                                {#snippet child({ props })}
                                    <Button
                                        {...props}
                                        variant="ghost"
                                        size="icon-sm"
                                        aria-label={'Options for ' + column.name}
                                    >
                                        <More />
                                    </Button>
                                {/snippet}
                            </Menu.Trigger>
                            <Menu.Content>
                                <Menu.Group>
                                    <Menu.Item
                                        disabled={statuses.filter((s) => s.key !== 'todo')[0]
                                            ?.key === column.key}
                                        onclick={() =>
                                            reorder(
                                                column.key,
                                                statuses[
                                                    statuses.findIndex(
                                                        (s) => s.key === column.key,
                                                    ) - 1
                                                ].key,
                                            )}
                                    >
                                        {#if list}<ArrowUp /> Move up{:else}<ArrowLeft /> Move left{/if}
                                    </Menu.Item>
                                    <Menu.Item
                                        disabled={statuses.at(-1)?.key === column.key}
                                        onclick={() =>
                                            reorder(
                                                column.key,
                                                statuses[
                                                    statuses.findIndex(
                                                        (s) => s.key === column.key,
                                                    ) + 2
                                                ]?.key ?? null,
                                            )}
                                    >
                                        {#if list}<ArrowDown /> Move down{:else}<ArrowRight /> Move right{/if}
                                    </Menu.Item>
                                    <Menu.Item onclick={() => edit(column.key, column.name)}>
                                        <Pencil /> Rename tag
                                    </Menu.Item>
                                    {#if column.key !== 'todo'}
                                        <Menu.Item
                                            variant="destructive"
                                            disabled={column.cards.length > 0}
                                            onclick={() => removeStatus(column.key)}
                                        >
                                            <Trash2 /> Delete tag
                                        </Menu.Item>
                                    {/if}
                                </Menu.Group>
                            </Menu.Content>
                        </Menu.Root>{/if}
                </div>{/if}
            {#if editing === column.key}{@render statusForm()}{/if}
            <Item.Group class={list ? 'gap-0' : 'gap-2'}>
                {#each column.cards as entry, i (entry.task.id)}
                    <div
                        data-card={entry.task.id}
                        class:ring-2={target?.parent === entry.task.id}
                        class:opacity-40={drag?.id === entry.task.id}
                        style:margin-inline-start={Math.min(entry.depth, 5) + 'rem'}
                        class:border-t-2={target?.key === column.key &&
                            target?.before === entry.task.id}
                    >
                        {#if list && i > 0}<div class="mx-3 h-px bg-border/60"></div>{/if}
                        <TaskItem
                            task={entry.task}
                            card={!list}
                            start={(e) => start(e, entry.task)}
                            complete={() => complete(entry.task)}
                            open={() => {
                                if (!suppressClick) open(entry.task);
                            }}
                        />
                    </div>
                {/each}
            </Item.Group>
            {#if !column.cards.length}<button
                    onclick={() => create(column.key)}
                    class="w-full rounded-lg border border-dashed p-3 text-sm text-muted-foreground"
                >
                    Add task
                </button>{/if}
        </section>
    {/each}
    {#if completedTasks.length}
        <section
            aria-label="Completed"
            class={list
                ? 'rounded-xl bg-card px-2 py-1'
                : 'w-72 max-w-[85%] shrink-0 rounded-xl bg-muted/45 p-2'}
        >
            <h2 class="flex items-center gap-2 py-2 text-sm font-semibold">
                Completed <small class="text-muted-foreground">
                    {completedTasks.length}
                </small>
            </h2>
            <Item.Group class={list ? 'gap-0' : 'gap-2'}>
                {#each completedTasks as task, i (task.id)}
                    {#if list && i > 0}<div class="mx-3 h-px bg-border/60"></div>{/if}
                    <TaskItem
                        {task}
                        card={!list}
                        open={() => open(task)}
                        complete={() => complete(task)}
                    />
                {/each}
            </Item.Group>
        </section>
    {/if}
    {#if manageTags}<div class="flex-none has-[form]:w-60">
            {#if editing === ''}{@render statusForm()}{:else}
                <Button variant="ghost" size="sm" onclick={() => edit('')}>
                    <Plus />
                    Add tag
                </Button>
            {/if}
        </div>
    {/if}
</div>
{#if drag}
    <div
        class="pointer-events-none fixed z-30 max-w-60 rounded-lg border border-primary bg-popover px-3 py-2 text-sm"
        style:left={drag.x + 10 + 'px'}
        style:top={drag.y + 9 + 'px'}
    >
        {target?.parent
            ? 'Nest under ' + tasks.find((t) => t.id === target?.parent)?.title
            : target
              ? 'Move to ' + statuses.find((s) => s.key === target?.key)?.name
              : drag.label}
    </div>
{/if}
{#snippet statusForm()}
    <form class="mb-2 flex flex-wrap gap-1 [&_input]:basis-full" onsubmit={save}>
        <Input
            aria-label="Tag name"
            placeholder="Tag name"
            maxlength={60}
            bind:value={name}
            bind:ref={nameInput}
        />
        <Button type="submit" size="sm" disabled={pending || !name.trim()}>Save</Button>
        <Button size="sm" variant="ghost" onclick={() => (editing = null)}>Cancel</Button>
    </form>
{/snippet}
