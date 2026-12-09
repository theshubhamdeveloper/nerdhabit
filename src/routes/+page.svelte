<script lang="ts">
    import House from '@lucide/svelte/icons/house';
    import ChartNoAxesColumn from '@lucide/svelte/icons/chart-no-axes-column';
    import CheckSquare from '@lucide/svelte/icons/square-check-big';
    import Repeat2 from '@lucide/svelte/icons/repeat-2';
    import Timer from '@lucide/svelte/icons/timer';
    import * as Tabs from '#lib/components/ui/tabs/index.js';
    import TaskWorkspace from '#lib/components/TaskWorkspace.svelte';

    import ThemeMenu from '#lib/components/ThemeMenu.svelte';

    import { now } from '#lib/clock.js';
    import { Kbd } from '#lib/components/ui/kbd/index.js';
    import { tick, onMount } from 'svelte';
    import type { Task_Serialize as Task } from '#lib/bindings.js';
    import { localToday, clockTime } from '#lib/components/calendar/schedule.js';

    let tasks = $state<Task[]>([]);
    let workspace = $state<TaskWorkspace>();
    const next = $derived.by(() => {
        const today = localToday().toString();
        const minute = $now.getHours() * 60 + $now.getMinutes();
        return tasks
            .filter(
                (t) =>
                    !t.completed &&
                    t.start_minute !== null &&
                    t.due_date &&
                    (t.due_date > today || (t.due_date === today && t.start_minute >= minute)),
            )
            .sort(
                (a, b) =>
                    a.due_date!.localeCompare(b.due_date!) || a.start_minute! - b.start_minute!,
            )[0];
    });
    let modifier = $state('Ctrl');
    onMount(() => {
        modifier = /Mac|iPhone|iPad/.test(navigator.platform) ? '⌘' : 'Ctrl';
    });

    async function openTask(id?: number) {
        activeTab = 'tasks';
        await tick();
        if (id != null) workspace?.openById(id);
        else workspace?.openSearch();
    }

    const sections = [
        { id: 'today', label: 'Today', icon: House, title: 'Today' },
        { id: 'tasks', label: 'Tasks', icon: CheckSquare, title: 'Tasks' },
        { id: 'focus', label: 'Focus', icon: Timer, title: 'Focus' },
        { id: 'habits', label: 'Habits', icon: Repeat2, title: 'Habits' },
        {
            id: 'insights',
            label: 'Insights',
            icon: ChartNoAxesColumn,
            title: 'Insights',
        },
    ] as const;

    let activeTab = $state('tasks');
</script>

<main class="flex h-dvh w-full min-w-0 flex-col overflow-hidden bg-background">
    <Tabs.Root bind:value={activeTab} class="min-h-0 min-w-0 flex-1 flex-col gap-0">
        <div class="min-h-0 w-full flex-1">
            {#each sections as section (section.id)}
                <Tabs.Content
                    value={section.id}
                    class="h-full min-w-0 overflow-auto"
                    aria-label={section.label}
                >
                    {#if section.id === 'tasks'}
                        <TaskWorkspace
                            bind:this={workspace}
                            onloadtasks={(rows) => (tasks = rows)}
                        />
                    {:else if section.id === 'today'}
                        {#each tasks.filter((t) => !t.completed && t.due_date === localToday().toString()) as task}
                            <button
                                class="flex w-full items-center justify-between border-b p-3 text-left hover:bg-muted"
                                onclick={() => openTask(task.id)}
                            >
                                {task.title}<small>
                                    {task.start_minute == null
                                        ? 'All day'
                                        : clockTime(task.start_minute)}
                                </small>
                            </button>
                        {:else}<p class="p-3 text-muted-foreground">No tasks due today.</p>{/each}
                    {/if}
                </Tabs.Content>
            {/each}
        </div>
        <footer class="shrink-0 border-t bg-background">
            <div
                class="mx-auto flex w-full max-w-[84rem] items-center justify-center gap-4 px-2 py-1 pb-[max(.35rem,env(safe-area-inset-bottom))] lg:justify-between sm:px-4 lg:py-2"
            >
                <div class="hidden min-w-0 flex-1 items-center gap-4 lg:flex">
                    <div class="grid">
                        <b class="text-lg tabular-nums">
                            {$now.toLocaleTimeString(undefined, {
                                hour: 'numeric',
                                minute: '2-digit',
                            })}
                        </b><small class="text-muted-foreground">
                            {$now.toLocaleDateString(undefined, {
                                weekday: 'short',
                                day: 'numeric',
                                month: 'short',
                            })}
                        </small>
                    </div>
                    {#if next}
                        <button
                            class="grid min-w-0 border-l pl-3 text-left"
                            onclick={() => openTask(next.id)}
                        >
                            <small class="text-muted-foreground">
                                Next · {next.due_date !== localToday().toString()
                                    ? next.due_date
                                    : ''}
                                {clockTime(next.start_minute!)}
                            </small><span class="max-w-36 truncate text-sm">
                                {next.title}
                            </span>
                        </button>
                    {/if}
                </div>
                <nav class="min-w-0 flex-1 lg:flex-none" aria-label="Main navigation">
                    <Tabs.List
                        class="grid h-auto w-full grid-cols-5 gap-0 bg-transparent p-0 lg:flex lg:gap-1"
                        aria-label="Main sections"
                    >
                        {#each sections as section (section.id)}
                            <Tabs.Trigger
                                value={section.id}
                                class="min-h-11 min-w-0 flex-col gap-1 px-0 text-[.65rem] data-active:text-primary lg:flex-row lg:px-3 lg:text-sm lg:data-active:bg-primary lg:data-active:text-primary-foreground"
                            >
                                <section.icon />
                                <span>{section.label}</span>
                            </Tabs.Trigger>
                        {/each}
                    </Tabs.List>
                </nav>
                <div class="flex items-center justify-end gap-3 lg:flex-1">
                    <button
                        class="hidden items-center gap-3 rounded-lg border px-3 py-1 text-sm lg:flex"
                        onclick={() => openTask()}
                    >
                        Search <Kbd>{modifier} K</Kbd>
                    </button>
                    <ThemeMenu />
                </div>
            </div>
        </footer>
    </Tabs.Root>
</main>
