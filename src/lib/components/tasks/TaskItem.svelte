<script lang="ts">
    import TaskCheck from './TaskCheck.svelte';
    import type { Task_Serialize as Task } from '#lib/bindings.js';
    import { dateLabel } from '../calendar/schedule';

    let {
        task,
        open,
        complete,
        start,
        card = false,
    }: {
        task: Task;
        open: () => void;
        complete: () => void;
        start?: (event: PointerEvent) => void;
        card?: boolean;
    } = $props();
    const priority = $derived(
        task.priority === 'high' ? 'var(--destructive)' : 'var(--priority-' + task.priority + ')',
    );
</script>

<div
    class={[
        'relative flex min-h-11 min-w-0 items-center gap-3 rounded-lg px-3 hover:bg-muted/50',
        card && 'border bg-background py-2',
    ]}
>
    <TaskCheck
        checked={task.completed}
        priority={task.priority}
        onchange={complete}
        label={(task.completed ? 'Reopen ' : 'Complete ') + task.title}
    />
    <button
        class="absolute inset-0 rounded-lg"
        aria-label={'Open ' + task.title}
        onclick={open}
        class:cursor-grab={!!start}
        class:touch-none={!!start}
        onpointerdown={start}
    ></button>
    <span
        class="pointer-events-none min-w-0 flex-1 break-words text-sm"
        class:line-through={task.completed}
    >
        {task.title}
    </span>
    {#if task.due_date}<small class="pointer-events-none shrink-0 text-muted-foreground">
            {dateLabel(task.due_date, { month: 'short', day: 'numeric' })}
        </small>{/if}
</div>
