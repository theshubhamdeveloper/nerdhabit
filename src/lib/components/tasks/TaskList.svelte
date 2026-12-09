<script lang="ts">
    import ProjectGlyph from './ProjectGlyph.svelte';
    import { tick } from 'svelte';
    import TaskSchedule from './TaskSchedule.svelte';
    import PriorityFlags from './PriorityFlags.svelte';
    import * as Popover from '#lib/components/ui/popover/index.js';
    import { ChevronDown } from '@lucide/svelte';
    import type { DateValue } from '@internationalized/date';
    import type { NewTask_Deserialize as Draft, Project } from '#lib/bindings.js';
    import { minuteOfDay } from '../calendar/schedule';
    import * as Menu from '#lib/components/ui/dropdown-menu/index.js';

    let date = $state<DateValue>(),
        start = $state(''),
        duration = $state<number>(),
        repeat = $state(''),
        priority = $state('medium'),
        project = $state('');
    import Plus from '@lucide/svelte/icons/plus';
    import * as InputGroup from '#lib/components/ui/input-group/index.js';

    let {
        add,
        projects,
        projectId,
        busy,
    }: {
        add: (title: string, fields: Partial<Draft>) => Promise<boolean>;
        projects: Project[];
        projectId: number | null;
        busy: boolean;
    } = $props();
    const destination = $derived(
        projects.find((p) => (project ? String(p.id) === project : p.id === projectId)) ??
            projects.find((p) => p.name === 'Inbox'),
    );
    let title = $state(''),
        input = $state<HTMLInputElement | null>(null);

    export function clearCapture(original: string) {
        if (title === original) title = '';
    }

    export function focus() {
        input?.focus();
        input?.scrollIntoView({ block: 'nearest' });
    }

    async function submit(e: SubmitEvent) {
        e.preventDefault();
        const text = title.trim();
        if (!text || busy) return;
        if (
            await add(text, {
                due_date: date?.toString() ?? null,
                start_minute: date ? minuteOfDay(start) : null,
                duration_minutes: duration ?? (start ? 30 : null),
                recurrence: date && repeat ? repeat : null,
                priority,
                ...(project ? { project_id: Number(project) } : {}),
            })
        ) {
            date = undefined;
            start = '';
            duration = undefined;
            repeat = '';
            priority = 'medium';
            project = '';
            if (title.trim() === text) title = '';
            await tick();
            input?.focus();
        }
    }
</script>

<div class="grid min-w-0 content-start gap-5">
    <form class="capture" onsubmit={submit}>
        <InputGroup.Root class="h-12 rounded-xl border-border bg-card px-2">
            <InputGroup.Addon>
                <Plus />
            </InputGroup.Addon>
            <InputGroup.Input
                bind:ref={input}
                bind:value={title}
                aria-label="New task title"
                placeholder="Add a task and press Enter…"
                autocomplete="off"
                enterkeyhint="done"
            />
            <InputGroup.Addon align="inline-end">
                <TaskSchedule compact bind:date bind:start bind:duration bind:repeat />
                <Popover.Root>
                    <Popover.Trigger aria-label="Task properties" class="p-1">
                        <ChevronDown size={16} />
                    </Popover.Trigger>
                    <Popover.Content class="w-52 grid gap-2">
                        <span class="text-xs">Priority</span>
                        <PriorityFlags inline bind:value={priority} />
                        <span class="text-xs">Project</span>
                        <Menu.Root>
                            <Menu.Trigger
                                aria-label="Choose project"
                                class="flex items-center gap-2 rounded-md px-2 py-1 text-sm"
                            >
                                <ProjectGlyph icon={destination?.icon} />{destination?.name ??
                                    'Inbox'}<ChevronDown size={14} class="ms-auto" />
                            </Menu.Trigger>
                            <Menu.Content>
                                <Menu.RadioGroup
                                    value={String(destination?.id)}
                                    onValueChange={(value) => (project = value)}
                                >
                                    {#each projects as p (p.id)}
                                        <Menu.RadioItem value={String(p.id)} closeOnSelect>
                                            <ProjectGlyph icon={p.icon} />{p.name}
                                        </Menu.RadioItem>
                                    {/each}
                                </Menu.RadioGroup>
                            </Menu.Content>
                        </Menu.Root>
                    </Popover.Content>
                </Popover.Root>
            </InputGroup.Addon>
        </InputGroup.Root>
    </form>
</div>
