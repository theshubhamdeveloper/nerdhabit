<script lang="ts">
    import ProjectGlyph from './ProjectGlyph.svelte';
    import * as Dialog from '#lib/components/ui/dialog/index.js';
    import TaskCheck from './TaskCheck.svelte';
    import * as Menu from '#lib/components/ui/dropdown-menu/index.js';
    import TaskSchedule from './TaskSchedule.svelte';
    import PriorityFlags from './PriorityFlags.svelte';
    import { Ellipsis as MenuIcon, Folder, Layers, Check, CornerUpLeft } from '@lucide/svelte';
    import { untrack } from 'svelte';
    import { parseDate, type DateValue } from '@internationalized/date';
    import { Button } from '#lib/components/ui/button/index.js';
    import { Input } from '#lib/components/ui/input/index.js';
    import MarkdownNote from './MarkdownNote.svelte';

    import Trash from '@lucide/svelte/icons/trash-2';
    import Plus from '@lucide/svelte/icons/plus';
    import {
        commands,
        type Task_Serialize as Task,
        type NewTask_Deserialize as Draft,
        type Project,
        type BoardStatus,
    } from '#lib/bindings.js';
    import { minuteOfDay, timeInput } from '../calendar/schedule';
    let {
        openChild,
        initial,
        autosave,
        task,
        statuses,
        projects,
        save,
        remove,
        mutate,
        busy,
    }: {
        openChild: (id: number) => void;
        initial: Draft;
        autosave: (id: number, patch: Partial<Draft>) => void;
        task?: Task;
        statuses: BoardStatus[];
        projects: Project[];
        busy: boolean;
        save: (input: Draft) => Promise<void>;
        remove: () => void;
        mutate: (action: () => Promise<unknown>) => Promise<boolean>;
    } = $props();
    const seed = untrack(() => initial);
    let title = $state(seed.title),
        notes = $state(seed.description ?? ''),
        status = $state(seed.status),
        priority = $state(seed.priority);
    let project = $state(
        String(seed.project_id ?? untrack(() => projects.find((p) => p.name === 'Inbox')?.id)),
    );
    let date = $state<DateValue | undefined>(seed.due_date ? parseDate(seed.due_date) : undefined);
    let start = $state(seed.start_minute != null ? timeInput(seed.start_minute) : '');
    let duration = $state<number | undefined>(seed.duration_minutes ?? undefined);
    let repeat = $state(seed.recurrence ?? '');
    let parent = $state(String(seed.parent_id ?? 'root'));
    let confirmDelete = $state(false),
        subtask = $state('');
    const from = $derived(date ? minuteOfDay(start) : null);
    const estimate = $derived(duration ?? (from === null ? null : 30));
    let completed = $state(seed.completed);
    const draft = $derived<Draft>({
        title: title.trim(),
        description: notes.trim() ? notes : null,
        project_id: Number(project),
        due_date: date?.toString() ?? null,
        start_minute: from,
        duration_minutes: estimate,
        priority,
        status,
        completed,
        recurrence: date && repeat ? repeat : null,
        parent_id: parent === 'root' ? null : Number(parent),
    });
    let previous = untrack(() => ({ ...draft }));
    $effect(() => {
        const next = { ...draft };
        if (!task || !next.title) return;
        const patch = Object.fromEntries(
            Object.entries(next).filter(([k, v]) => v !== previous[k as keyof Draft]),
        );
        if (Object.keys(patch).length) {
            previous = next;
            untrack(() => autosave(task!.id, patch));
        }
    });
    async function submit(e: SubmitEvent) {
        e.preventDefault();
        if (!task && draft.title) await save(draft);
    }
    let subtaskInput = $state<HTMLInputElement | null>(null);
    async function addStep() {
        if (!task || !subtask.trim() || busy) return;
        if (await mutate(() => commands.addSubtask(task!.id, subtask.trim()))) subtask = '';
    }
</script>

<div class="flex min-w-0 flex-1 flex-col">
    <form onsubmit={submit} class="grid min-w-0 gap-3">
        <div class="flex flex-wrap items-center gap-2 py-1">
            <TaskCheck bind:checked={completed} {priority} label="Task completed" /><TaskSchedule
                compact
                bind:date
                bind:start
                bind:duration
                bind:repeat
            />
            <PriorityFlags bind:value={priority} />
        </div>
        <Input
            aria-label="Task title"
            class="h-auto rounded-none border-0 bg-transparent px-0 py-1 text-xl! font-semibold shadow-none focus-visible:ring-0"
            bind:value={title}
            placeholder="Task title"
            required
        />

        <MarkdownNote
            bind:value={notes}
            focusChecklist={task ? () => subtaskInput?.focus() : undefined}
        >
            {#snippet checklist()}
                {#if task}
                    {#each task.subtasks as step (step.id)}
                        <div class="group flex min-h-8 items-center gap-2">
                            <TaskCheck
                                checked={step.completed}
                                label={'Complete ' + step.title}
                                disabled={busy}
                                onchange={(done) =>
                                    void mutate(() => commands.setSubtaskCompleted(step.id, done))}
                            />
                            <button
                                type="button"
                                class="min-w-0 flex-1 break-words text-start text-sm"
                                class:line-through={step.completed}
                                onclick={() => openChild(step.id)}
                            >
                                {step.title}
                            </button>
                            <Button
                                type="button"
                                variant="destructive"
                                size="icon-xs"
                                disabled={busy}
                                class="opacity-0 group-hover:opacity-100 group-focus-within:opacity-100 [@media(hover:none)]:opacity-100"
                                aria-label={'Remove ' + step.title}
                                onclick={() => mutate(() => commands.deleteSubtask(step.id))}
                            >
                                <Trash />
                            </Button>
                        </div>
                    {/each}
                    <div class="flex min-h-8 items-center gap-2">
                        <Plus size={16} class="shrink-0 text-muted-foreground" />
                        <Input
                            bind:ref={subtaskInput}
                            bind:value={subtask}
                            aria-label="New subtask"
                            placeholder="Add a subtask…"
                            class="h-8 min-w-0 border-0 bg-transparent px-1 shadow-none dark:bg-transparent"
                            onkeydown={(e) => {
                                if (e.key === 'Enter' && !e.isComposing) {
                                    e.preventDefault();
                                    void addStep();
                                }
                            }}
                        />
                        {#if subtask.trim()}
                            <Button
                                type="button"
                                variant="ghost"
                                size="sm"
                                disabled={busy}
                                onclick={addStep}
                            >
                                Add
                            </Button>
                        {/if}
                    </div>
                {/if}
            {/snippet}
        </MarkdownNote>
        {#if !task}<Button class="justify-self-end" type="submit" disabled={busy || !title.trim()}>
                Add task
            </Button>{/if}
    </form>
    <footer class="sticky bottom-0 mt-auto flex justify-end pt-2">
        <Menu.Root>
            <Menu.Trigger
                type="button"
                class="rounded-md p-2 hover:bg-muted"
                aria-label="Task actions"
            >
                <MenuIcon size={16} />
            </Menu.Trigger><Menu.Content side="top" align="end">
                <Menu.Group>
                    <Menu.Sub>
                        <Menu.SubTrigger>
                            <Folder />Move to project
                        </Menu.SubTrigger><Menu.SubContent>
                            {#each projects as p}<Menu.Item
                                    onclick={() => {
                                        if (project !== String(p.id)) {
                                            project = String(p.id);
                                            status = 'todo';
                                            parent = 'root';
                                        }
                                    }}
                                >
                                    <ProjectGlyph icon={p.icon} />{p.name}
                                </Menu.Item>{/each}
                        </Menu.SubContent>
                    </Menu.Sub>
                    <Menu.Sub>
                        <Menu.SubTrigger><Layers />Tag</Menu.SubTrigger><Menu.SubContent>
                            {#each statuses.filter((g) => g.key === 'todo' || g.project_id === Number(project)) as g}<Menu.Item
                                    onclick={() => (status = g.key)}
                                >
                                    <Layers />{g.name}
                                </Menu.Item>{/each}
                        </Menu.SubContent>
                    </Menu.Sub>
                    {#if parent !== 'root'}<Menu.Item onclick={() => (parent = 'root')}>
                            Make top-level task
                        </Menu.Item>{/if}
                    {#if task}<Menu.Item
                            variant="destructive"
                            onclick={() => (confirmDelete = true)}
                        >
                            <Trash />Delete task
                        </Menu.Item>{/if}
                </Menu.Group>
            </Menu.Content>
        </Menu.Root>
    </footer>
</div>

<Dialog.Root bind:open={confirmDelete}>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>Delete task?</Dialog.Title><Dialog.Description>
                “{title}”{task?.subtasks.length ? ' and its subtasks' : ''} will be permanently deleted.
            </Dialog.Description>
        </Dialog.Header><Dialog.Footer>
            <Button variant="ghost" onclick={() => (confirmDelete = false)}>Cancel</Button><Button
                variant="destructive"
                disabled={busy}
                onclick={remove}
            >
                Delete task
            </Button>
        </Dialog.Footer>
    </Dialog.Content>
</Dialog.Root>
