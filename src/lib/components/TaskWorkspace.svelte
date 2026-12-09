<script lang="ts">
    import ProjectGlyph from './tasks/ProjectGlyph.svelte';
    import * as Drawer from '#lib/components/ui/drawer/index.js';

    import { MediaQuery } from 'svelte/reactivity';
    import { onMount, tick, untrack } from 'svelte';
    import { isTauri } from '@tauri-apps/api/core';
    import { toast } from 'svelte-sonner';
    import List from '@lucide/svelte/icons/list';
    import Columns from '@lucide/svelte/icons/columns-3';
    import Calendar from '@lucide/svelte/icons/calendar-days';
    import Plus from '@lucide/svelte/icons/plus';
    import X from '@lucide/svelte/icons/x';
    import * as Tabs from '#lib/components/ui/tabs/index.js';
    import * as Popover from '#lib/components/ui/popover/index.js';
    import * as Dialog from '#lib/components/ui/dialog/index.js';
    import * as InputGroup from '#lib/components/ui/input-group/index.js';
    import { Button } from '#lib/components/ui/button/index.js';
    import {
        commands,
        type BoardStatus,
        type Project,
        type Task_Serialize as Task,
        type NewTask_Deserialize as Draft,
    } from '#lib/bindings.js';
    import {
        Check,
        ArrowLeft,
        ArrowRight,
        ArrowUpDown,
        Tags,
        Pencil,
        Flag,
        LayoutList,
        Folders,
    } from '@lucide/svelte';
    import { projectIcons, projectIcon } from './tasks/project-icons';
    import * as Menu from '#lib/components/ui/dropdown-menu/index.js';
    import { Ellipsis, Folder, ChevronDown } from '@lucide/svelte';
    import TaskItem from './tasks/TaskItem.svelte';
    import DetailPane from './tasks/DetailPane.svelte';
    import { Trash2, CornerLeftUp } from '@lucide/svelte';
    import { Input } from '#lib/components/ui/input/index.js';
    import TaskList from './tasks/TaskList.svelte';
    import TaskBoard from './tasks/TaskBoard.svelte';
    import TaskEditor from './tasks/TaskEditor.svelte';
    import PlannerCalendar from './calendar/PlannerCalendar.svelte';
    import { localToday, type Slot } from './calendar/schedule';

    let { onloadtasks }: { onloadtasks: (rows: Task[]) => void } = $props();
    const views = [
        { id: 'list', name: 'List', icon: List },
        { id: 'board', name: 'Board', icon: Columns },
        { id: 'calendar', name: 'Calendar', icon: Calendar },
    ];
    const groupingOptions = [
        { name: 'None', icon: LayoutList },
        { name: 'Tag', icon: Tags },
        { name: 'Date', icon: Calendar },
        { name: 'Priority', icon: Flag },
    ];
    let tasks = $state<Task[]>([]),
        projects = $state<Project[]>([]),
        statuses = $state<BoardStatus[]>([]);
    let ready = $state(false),
        busy = $state(false),
        error = $state('');
    let view = $state('list'),
        searchOpen = $state(false),
        query = $state(''),
        projectId = $state<number | null>(null);
    let includeDone = $state(true);
    let projectsOpen = $state(false),
        newProject = $state('');
    let editorOpen = $state(false),
        editorKey = $state(0),
        editId = $state<number | null>(null),
        initial = $state<Draft>({
            title: '',
            status: 'todo',
            priority: 'medium',
            completed: false,
        });
    let searchInput = $state<HTMLInputElement | null>(null),
        list = $state<TaskList>();
    let calendarDate = $state(localToday().toString());
    let calendarMode = $state('Week');
    const active = $derived(tasks.find((t) => t.id === editId));
    const matching = $derived(
        tasks.filter(
            (t) =>
                (projectId === null || t.project_id === projectId) &&
                (!query.trim() ||
                    [t.title, t.description, t.project_name].some((v) =>
                        v?.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase()),
                    )),
        ),
    );
    const visible = $derived(matching.filter((t) => includeDone || !t.completed));
    const events = $derived(
        visible
            .filter((t) => t.due_date)
            .map((t) => ({
                id: t.id,
                title: t.title,
                date: t.due_date!,
                start: t.start_minute,
                duration: t.duration_minutes,
                color: projects.find((p) => p.id === t.project_id)?.color,
            })),
    );
    const unscheduled = $derived(visible.filter((t) => !t.due_date));

    async function refresh() {
        const [nextTasks, nextProjects, nextStatuses] = await Promise.all([
            commands.listTasks(),
            commands.listProjects(),
            commands.listStatuses(),
        ]);
        tasks = nextTasks;
        onloadtasks(tasks);
        projects = nextProjects;
        if (!ready) projectId = projects.find((p) => p.name === 'Inbox')?.id ?? null;
        statuses = nextStatuses;
        ready = true;
        error = '';
    }

    async function load() {
        if (!isTauri()) {
            error = 'Open the Nerdhabit app to access your local tasks.';
            return;
        }
        try {
            await refresh();
        } catch (e) {
            error = String(e);
        }
    }

    onMount(() => {
        void load();
    });

    async function mutate(action: () => Promise<unknown>, message?: string) {
        if (busy) return false;
        busy = true;
        try {
            await writes;
            await action();
        } catch (e) {
            toast.error(String(e));
            busy = false;
            return false;
        }
        try {
            await refresh();
            if (message) toast.success(message);
        } catch (e) {
            error = 'Saved, but the workspace could not reload. ' + String(e);
        } finally {
            busy = false;
        }
        return true;
    }

    function draft(title = '', status = 'todo', slot?: Slot): Draft {
        return {
            title,
            project_id: projectId ?? projects.find((p) => p.name === 'Inbox')?.id ?? null,
            status,
            completed: false,
            priority: 'medium',
            due_date: slot?.date ?? (view === 'calendar' ? calendarDate : null),
            start_minute: slot?.start ?? null,
            duration_minutes: slot?.start != null ? (slot.duration ?? 30) : null,
        };
    }

    export async function openById(id: number) {
        if (!ready) await load();
        const task = tasks.find((t) => t.id === id);
        if (task) edit(task);
    }

    export async function openSearch() {
        if (!ready) await load();
        searchOpen = false;
        await search();
    }

    function edit(task: Task) {
        editId = task.id;
        initial = { ...task };
        editorKey++;
        editorOpen = true;
    }

    function create(title = '', status = 'todo', slot?: Slot) {
        editId = null;
        initial = draft(title, status, slot);
        editorKey++;
        editorOpen = true;
    }

    function revealNew() {
        if (view === 'list') {
            query = '';
            searchOpen = false;
        }
    }

    async function save(input: Draft) {
        const id = editId;
        if (
            await mutate(
                () =>
                    id === null
                        ? commands.createTask(input)
                        : commands.updateTask({ ...input, id }),
                id === null ? 'Task added' : 'Changes saved',
            )
        ) {
            if (id === null) {
                if (view === 'list') list?.clearCapture(initial.title);
                revealNew();
                if (projectId !== null) projectId = input.project_id ?? null;
            }
            editorOpen = false;
        }
    }

    async function quickAdd(title: string, fields: Partial<Draft>) {
        const ok = await mutate(
            () => commands.createTask({ ...draft(title), ...fields }),
            'Task added',
        );
        if (ok) revealNew();
        return ok;
    }

    async function search() {
        searchOpen = !searchOpen;
        if (!searchOpen) {
            query = '';
            return;
        }
        await tick();
        searchInput?.focus();
    }

    function shortcuts(e: KeyboardEvent) {
        const el = e.target as HTMLElement;
        if (editorOpen || projectsOpen || el?.closest('[role="dialog"],[role="menu"]')) return;
        if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
            e.preventDefault();
            void search();
            return;
        }
        if (
            e.metaKey ||
            e.ctrlKey ||
            e.altKey ||
            el?.closest('input,textarea,select,[contenteditable=true]')
        )
            return;
        if (e.key === 'n' && ready) {
            e.preventDefault();
            if (view === 'list') list?.focus();
            else create();
        }
    }

    async function createProject(e: SubmitEvent) {
        e.preventDefault();
        let added: Project | undefined;
        if (
            (await mutate(async () => {
                added = await commands.createProject({ name: newProject.trim() });
            }, 'Project created')) &&
            added
        ) {
            projectId = added.id;
            newProject = '';
            projectsOpen = false;
        }
    }

    let editingProject = $state(false),
        projectName = $state(''),
        projectIconDraft = $state('folder'),
        deletingProject = $state(false);
    const wide = new MediaQuery('(min-width: 760px)');
    const split = $derived(wide.current && view === 'list' && editId !== null && editorOpen);
    const selected = $derived(projects.find((p) => p.id === projectId));
    let grouping = $state<string | null>(null),
        sortBy = $state('Manual');
    const groupBy = $derived(grouping ?? (projectId === null ? 'Date' : 'Tag'));
    const viewTasks = $derived.by(() => {
        const ranks: Record<string, number> = { high: 0, medium: 1, low: 2, none: 3 };
        return [...visible].sort((a, b) =>
            sortBy === 'Title'
                ? a.title.localeCompare(b.title)
                : sortBy === 'Priority'
                  ? ranks[a.priority] - ranks[b.priority] || a.board_position - b.board_position
                  : sortBy === 'Date'
                    ? (a.due_date ?? '9999').localeCompare(b.due_date ?? '9999') ||
                      (a.start_minute ?? 1440) - (b.start_minute ?? 1440)
                    : a.board_position - b.board_position,
        );
    });

    function bucket(t: Task) {
        if (groupBy === 'None') return 'all';
        if (groupBy === 'Tag') return t.status;
        if (groupBy === 'Priority') return t.priority;
        const today = localToday(),
            d = t.due_date;
        return !d
            ? 'Rest'
            : d === today.toString()
              ? 'Today'
              : d < today.toString()
                ? 'Overdue'
                : d === today.add({ days: 1 }).toString()
                  ? 'Tomorrow'
                  : d <= today.add({ days: 7 }).toString()
                    ? 'Next 7 days'
                    : 'Rest';
    }

    const lanes = $derived(
        groupBy === 'Tag'
            ? statuses.filter(
                  (g) => g.key === 'todo' || projectId === null || g.project_id === projectId,
              )
            : (groupBy === 'None'
                  ? ['all']
                  : groupBy === 'Priority'
                    ? ['high', 'medium', 'low', 'none']
                    : ['Today', 'Overdue', 'Tomorrow', 'Next 7 days', 'Rest']
              ).map((key) => ({
                  key,
                  name: key === 'all' ? 'Tasks' : key[0].toUpperCase() + key.slice(1),
                  project_id: null,
              })),
    );

    function createInLane(key: string) {
        create('', groupBy === 'Tag' ? key : 'todo');
        if (groupBy === 'Priority') initial = { ...initial, priority: key };
        if (groupBy === 'Date') {
            const offsets: Record<string, number> = {
                Today: 0,
                Overdue: -1,
                Tomorrow: 1,
                'Next 7 days': 2,
            };
            initial = {
                ...initial,
                due_date:
                    key === 'Rest' ? null : localToday().add({ days: offsets[key] }).toString(),
            };
        }
    }

    async function moveTask(id: number, key: string, before: number | null, parent: number | null) {
        const task = tasks.find((t) => t.id === id);
        if (!task) return false;
        if (parent !== null && tasks.find((t) => t.id === parent)?.project_id !== task.project_id) {
            toast.error('Choose a parent in the same project.');
            return false;
        }
        if (groupBy === 'Tag') {
            const lane = statuses.find((s) => s.key === key);
            if (lane?.project_id && lane.project_id !== task.project_id) {
                toast.error('Choose a tag from this task’s project.');
                return false;
            }
            return mutate(() => commands.moveCard(id, key, before, parent));
        }
        if (groupBy === 'None')
            return mutate(() => commands.moveCard(id, task.status, null, parent));
        if (groupBy === 'Priority')
            return mutate(() =>
                commands.updateTask({
                    ...task,
                    priority: key,
                    parent_id: parent,
                }),
            );
        const offsets: Record<string, number> = {
            Today: 0,
            Overdue: -1,
            Tomorrow: 1,
            'Next 7 days': 2,
        };
        const date = key === 'Rest' ? null : localToday().add({ days: offsets[key] }).toString();
        return mutate(() =>
            commands.updateTask({
                ...task,
                parent_id: parent,
                due_date: date,
                start_minute: date ? task.start_minute : null,
                recurrence: date ? task.recurrence : null,
            }),
        );
    }

    const phone = new MediaQuery('(max-width: 650px)');
    let projectDrawer = $state(false),
        draggedProject = $state<number | null>(null);
    let projectOrder = $state<number[]>([]);
    let storedViews = $state<
        Record<
            string,
            {
                view: string;
                grouping: string | null;
                sort: string;
                done: boolean;
                query: string;
                calendarMode?: string;
            }
        >
    >({});
    let settingsReady = $state(false),
        loadedProject: string | null = null;
    onMount(() => {
        try {
            projectOrder = JSON.parse(localStorage.getItem('nerdhabit.project-order') ?? '[]');
            storedViews = JSON.parse(localStorage.getItem('nerdhabit.project-views') ?? '{}');
        } catch {}
        settingsReady = true;
    });
    const orderedProjects = $derived(
        [...projects].sort((a, b) => {
            const ai = projectOrder.indexOf(a.id),
                bi = projectOrder.indexOf(b.id);
            return (ai < 0 ? Infinity : ai) - (bi < 0 ? Infinity : bi);
        }),
    );
    $effect(() => {
        if (!settingsReady || !ready) return;
        const key = String(projectId);
        const snapshot = { view, grouping, sort: sortBy, done: includeDone, query, calendarMode };
        if (key !== loadedProject) {
            const prefs = untrack(() => storedViews[key]);
            view = prefs?.view ?? 'list';
            grouping = prefs?.grouping ?? null;
            sortBy = prefs?.sort ?? 'Manual';
            includeDone = prefs?.done ?? true;
            query = prefs?.query ?? '';
            calendarMode = prefs?.calendarMode ?? 'Week';
            loadedProject = key;
            return;
        }
        untrack(() => {
            storedViews[key] = snapshot;
        });
        untrack(() => localStorage.setItem('nerdhabit.project-views', JSON.stringify(storedViews)));
    });
    function moveProject(id: number, direction: number) {
        const ids = orderedProjects.map((p) => p.id),
            from = ids.indexOf(id),
            to = from + direction;
        if (to < 0 || to >= ids.length) return;
        [ids[from], ids[to]] = [ids[to], ids[from]];
        projectOrder = ids;
        localStorage.setItem('nerdhabit.project-order', JSON.stringify(ids));
    }
    function dropProject(event: DragEvent, id: number) {
        event.preventDefault();
        if (draggedProject === null || draggedProject === id) return;
        const ids = orderedProjects.map((p) => p.id).filter((p) => p !== draggedProject);
        const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
        ids.splice(
            ids.indexOf(id) + (event.clientX > rect.left + rect.width / 2 ? 1 : 0),
            0,
            draggedProject,
        );
        projectOrder = ids;
        draggedProject = null;
        localStorage.setItem('nerdhabit.project-order', JSON.stringify(ids));
    }
    let writes = Promise.resolve();

    function autosave(id: number, patch: Partial<Draft>) {
        writes = writes
            .then(async () => {
                const t = tasks.find((t) => t.id === id);
                if (!t) return;
                const row = await commands.updateTask({ ...t, ...patch, id });
                tasks = tasks.map((t) => (t.id === id ? row : t));
                onloadtasks(tasks);
            })
            .catch((e) => {
                toast.error('Could not save: ' + String(e));
            });
    }
</script>

<svelte:window
    onkeydown={(e) => {
        if (e.key === 'Escape') editorOpen = false;
        shortcuts(e);
    }}
/>
<Tabs.Root bind:value={view} class="h-full min-h-0 min-w-0 gap-0">
    <header class="mb-2 flex items-center gap-2 px-3 py-2">
        {#if phone.current}<Button variant="ghost" onclick={() => (projectDrawer = true)}>
                <ProjectGlyph icon={selected?.icon} />{selected?.name ?? 'All projects'}<ChevronDown
                />
            </Button>{:else}
            <Tabs.Root
                class="min-w-0 flex-1 overflow-x-auto"
                value={projectId === null ? 'all' : String(projectId)}
                onValueChange={(value) => {
                    projectId = value === 'all' ? null : Number(value);
                    editorOpen = false;
                }}
            >
                <Tabs.List aria-label="Projects" class="w-max">
                    {#each [{ id: null, name: 'All projects', icon: 'folder' }, ...orderedProjects] as p (p.id)}
                        <Tabs.Trigger
                            draggable={p.id !== null}
                            ondragstart={(e) => {
                                draggedProject = p.id;
                                e.dataTransfer?.setData('text/plain', String(p.id));
                            }}
                            ondragend={() => (draggedProject = null)}
                            ondragover={(e) => e.preventDefault()}
                            ondrop={(e) => {
                                if (p.id !== null) dropProject(e, p.id);
                            }}
                            value={p.id === null ? 'all' : String(p.id)}
                            disabled={!ready}
                        >
                            <ProjectGlyph icon={p.icon} />{p.name}
                        </Tabs.Trigger>
                    {/each}
                </Tabs.List>
            </Tabs.Root>
        {/if}
        <Button
            variant="ghost"
            size="icon-sm"
            aria-label="New project"
            disabled={!ready}
            onclick={() => (projectsOpen = true)}
        >
            <Plus />
        </Button>
        <Menu.Root>
            <Menu.Trigger class="ms-auto rounded-md p-2" aria-label="View and project options">
                <Ellipsis size={18} />
            </Menu.Trigger>
            <Menu.Content>
                <Menu.Group>
                    {#if selected}<Menu.Item onclick={() => moveProject(selected!.id, -1)}>
                            <ArrowLeft />Move project left
                        </Menu.Item><Menu.Item onclick={() => moveProject(selected!.id, 1)}>
                            <ArrowRight />Move project right
                        </Menu.Item>{/if}
                    <Menu.Label>View</Menu.Label>
                    {#each views as v}
                        <Menu.Item
                            onclick={() => {
                                view = v.id;
                                editorOpen = false;
                            }}
                        >
                            <v.icon />{v.name}
                            {#if view === v.id}
                                <Check class="ms-auto" />
                            {/if}
                        </Menu.Item>
                    {/each}
                    <Menu.Separator />
                    <Menu.Sub>
                        <Menu.SubTrigger>
                            <Tags />
                            Group by
                        </Menu.SubTrigger>
                        <Menu.SubContent>
                            <Menu.RadioGroup
                                value={groupBy}
                                onValueChange={(value) => (grouping = value)}
                            >
                                {#each groupingOptions as option}
                                    <Menu.RadioItem value={option.name} closeOnSelect>
                                        <option.icon />{option.name}
                                    </Menu.RadioItem>
                                {/each}
                            </Menu.RadioGroup>
                        </Menu.SubContent>
                    </Menu.Sub>
                    <Menu.Sub>
                        <Menu.SubTrigger>
                            <ArrowUpDown />
                            Sort by
                        </Menu.SubTrigger>
                        <Menu.SubContent>
                            {#each ['Manual', 'Title', 'Date', 'Priority'] as option}
                                <Menu.Item onclick={() => (sortBy = option)}>
                                    {option}
                                    {#if sortBy === option}
                                        <Check class="ms-auto" />
                                    {/if}
                                </Menu.Item>
                            {/each}
                        </Menu.SubContent>
                    </Menu.Sub>
                    <Menu.CheckboxItem bind:checked={includeDone}>Show completed</Menu.CheckboxItem>
                    {#if selected}
                        <Menu.Separator />
                        <Menu.Sub>
                            <Menu.SubTrigger>
                                <Folder />
                                Project icon
                            </Menu.SubTrigger>
                            <Menu.SubContent>
                                {#each ['📚', '💼', '🏠', '🎯', '🎨', '💻', '🌱', '🎵', '🏋️', '✈️', '⭐', '🧠'] as emoji}<Menu.Item
                                        onclick={() =>
                                            void mutate(() =>
                                                commands.setProjectIcon(
                                                    selected!.id,
                                                    'emoji:' + emoji,
                                                ),
                                            )}
                                    >
                                        <span>
                                            {emoji}
                                        </span>{emoji}{#if selected.icon === 'emoji:' + emoji}<Check
                                            />{/if}
                                    </Menu.Item>{/each}
                                {#each Object.entries(projectIcons) as [key, Icon]}
                                    <Menu.Item
                                        onclick={() =>
                                            void mutate(() =>
                                                commands.setProjectIcon(selected!.id, key),
                                            )}
                                    >
                                        <Icon />{key}
                                        {#if selected.icon === key}
                                            <Check class="ms-auto" />
                                        {/if}
                                    </Menu.Item>
                                {/each}
                            </Menu.SubContent>
                        </Menu.Sub>
                        {#if selected.name !== 'Inbox'}
                            <Menu.Item
                                onclick={() => {
                                    projectName = selected!.name;
                                    projectIconDraft = selected!.icon;
                                    deletingProject = false;
                                    editingProject = true;
                                }}
                            >
                                <Pencil />
                                Edit project
                            </Menu.Item>
                        {/if}
                    {/if}
                </Menu.Group>
            </Menu.Content>
        </Menu.Root>
    </header>
    {#if error}
        <p role="alert" class="px-3">
            {error}
            <Button size="sm" variant="outline" onclick={load}>Retry</Button>
        </p>
    {:else if !ready}<p role="status">Loading tasks…</p>
    {:else}
        {#if searchOpen}
            <div class="mb-2 px-3 sm:px-5">
                <InputGroup.Root>
                    <InputGroup.Input
                        bind:ref={searchInput}
                        bind:value={query}
                        aria-label="Search tasks"
                        placeholder="Search tasks…"
                    />
                    <InputGroup.Addon align="inline-end">
                        <InputGroup.Button onclick={search} aria-label="Close search">
                            <X />
                        </InputGroup.Button>
                    </InputGroup.Addon>
                </InputGroup.Root>
            </div>
        {/if}
        {#each ['list', 'board'] as layout}
            <Tabs.Content value={layout} class="min-h-0 overflow-hidden">
                {#if view === layout}
                    <div class="flex h-full min-w-0 gap-3">
                        <div class="flex min-h-0 min-w-0 flex-1 flex-col">
                            {#if layout === 'list' || projectId === null}
                                <div class="px-3 pb-2 sm:px-5">
                                    {#key projectId}
                                        <TaskList
                                            bind:this={list}
                                            {busy}
                                            add={quickAdd}
                                            {projects}
                                            {projectId}
                                        />
                                    {/key}
                                </div>
                            {/if}
                            <TaskBoard
                                list={layout === 'list'}
                                tasks={viewTasks}
                                statuses={lanes}
                                {bucket}
                                iconScope={groupBy + ':' + (projectId ?? 'all')}
                                groupingIcon={groupingOptions.find(
                                    (option) => option.name === groupBy,
                                )?.icon}
                                hideHeadings={groupBy === 'None'}
                                manualSort={sortBy === 'Manual'}
                                manageTags={groupBy === 'Tag' && projectId !== null}
                                open={edit}
                                create={createInLane}
                                complete={(t) =>
                                    void mutate(() =>
                                        commands.setTaskCompleted(t.id, !t.completed),
                                    )}
                                move={moveTask}
                                reorder={(key, before) =>
                                    void mutate(() => commands.reorderGroup(key, before))}
                                saveStatus={(key, name) =>
                                    mutate(() => commands.saveStatus(key, name, projectId!))}
                                removeStatus={(key) =>
                                    void mutate(() => commands.removeStatus(key))}
                            />
                        </div>
                        {#if split && layout === 'list'}
                            <DetailPane>
                                {@render detailHeading()}{@render editForm()}
                            </DetailPane>
                        {/if}
                    </div>
                {/if}
            </Tabs.Content>
        {/each}
        <Tabs.Content value="calendar" class="flex min-h-0 flex-col">
            {#if view === 'calendar'}
                <PlannerCalendar
                    bind:date={calendarDate}
                    bind:mode={calendarMode}
                    {events}
                    onopen={openById}
                    oncreate={(slot) => create('', 'todo', slot)}
                    onresize={(id, duration) => {
                        const task = tasks.find((t) => t.id === id);
                        if (task)
                            void mutate(() =>
                                commands.updateTask({ ...task, duration_minutes: duration }),
                            );
                    }}
                />
                <details
                    class="max-h-28 shrink-0 overflow-auto px-3 py-1 text-sm text-muted-foreground"
                >
                    <summary>No date · {unscheduled.length}</summary>
                    {#each unscheduled as task}
                        <Button size="sm" variant="ghost" onclick={() => edit(task)}>
                            {task.title}
                        </Button>
                    {/each}
                </details>
            {/if}
        </Tabs.Content>
    {/if}
</Tabs.Root>
{#snippet detailHeading()}
    {#if active?.parent_id}
        <Button variant="ghost" size="sm" onclick={() => openById(active!.parent_id!)}>
            <CornerLeftUp />{tasks.find((t) => t.id === active?.parent_id)?.title ?? 'Parent task'}
        </Button>
    {/if}
{/snippet}
{#snippet editForm()}
    {#key editorKey}
        <TaskEditor
            {initial}
            {autosave}
            openChild={openById}
            task={active}
            {statuses}
            {projects}
            {busy}
            {save}
            {mutate}
            remove={async () => {
                if (
                    editId !== null &&
                    (await mutate(() => commands.deleteTask(editId!), 'Task deleted'))
                )
                    editorOpen = false;
            }}
        />
    {/key}
{/snippet}
{#if !split}
    <Dialog.Root bind:open={editorOpen}>
        <Dialog.Content showCloseButton={false} class="max-h-[85dvh] overflow-y-auto">
            <Dialog.Header class="sr-only">
                <Dialog.Title>
                    {editId === null ? 'New task' : 'Task details'}
                </Dialog.Title>
                {#if active?.parent_id}{@render detailHeading()}{/if}
            </Dialog.Header>
            {@render editForm()}
        </Dialog.Content>
    </Dialog.Root>
{/if}

<Dialog.Root bind:open={projectsOpen}>
    <Dialog.Content>
        <Dialog.Title>New project</Dialog.Title>
        <form onsubmit={createProject}>
            <InputGroup.Root>
                <InputGroup.Input
                    aria-label="Project name"
                    placeholder="Project name"
                    bind:value={newProject}
                />
                <InputGroup.Addon align="inline-end">
                    <InputGroup.Button type="submit" disabled={busy || !newProject.trim()}>
                        Add
                    </InputGroup.Button>
                </InputGroup.Addon>
            </InputGroup.Root>
        </form>
    </Dialog.Content>
</Dialog.Root>
<Dialog.Root bind:open={editingProject}>
    <Dialog.Content>
        <Dialog.Title>Edit project</Dialog.Title>
        {#if selected}
            <form
                class="grid gap-3"
                onsubmit={async (e) => {
                    e.preventDefault();
                    if (
                        await mutate(async () => {
                            await commands.renameProject(selected!.id, projectName);
                            await commands.setProjectIcon(selected!.id, projectIconDraft);
                        })
                    )
                        editingProject = false;
                }}
            >
                <label for="edit-project-name">Project name</label><Input
                    id="edit-project-name"
                    bind:value={projectName}
                />
                <span class="text-sm">Project icon</span>
                <div class="flex flex-wrap gap-1">
                    {#each Object.entries(projectIcons) as [key, Icon]}<Button
                            type="button"
                            size="icon-sm"
                            variant={projectIconDraft === key ? 'secondary' : 'ghost'}
                            aria-label={key}
                            onclick={() => (projectIconDraft = key)}
                        >
                            <Icon />
                        </Button>{/each}
                    {#each ['📚', '💼', '🏠', '🎯', '🎨', '💻', '🌱', '🎵', '🏋️', '✈️', '⭐', '🧠'] as emoji}<Button
                            type="button"
                            size="icon-sm"
                            variant={projectIconDraft === 'emoji:' + emoji ? 'secondary' : 'ghost'}
                            aria-label={'Use ' + emoji}
                            onclick={() => (projectIconDraft = 'emoji:' + emoji)}
                        >
                            {emoji}
                        </Button>{/each}
                </div>
                <div class="flex justify-end gap-2">
                    <Button variant="ghost" onclick={() => (editingProject = false)}>
                        Cancel
                    </Button><Button type="submit" disabled={busy || !projectName.trim()}>
                        Save changes
                    </Button>
                </div>
            </form>
            <Button
                variant="destructive"
                onclick={() => {
                    editingProject = false;
                    deletingProject = true;
                }}
            >
                <Trash2 />Delete project
            </Button>
        {/if}
    </Dialog.Content>
</Dialog.Root>

<Drawer.Root bind:open={projectDrawer}>
    <Drawer.Content>
        <Drawer.Header><Drawer.Title>Projects</Drawer.Title></Drawer.Header>
        <div class="grid max-h-[65dvh] gap-1 overflow-auto p-4">
            {#each [{ id: null, name: 'All projects', icon: 'folder' }, ...orderedProjects] as p}<Button
                    variant={projectId === p.id ? 'secondary' : 'ghost'}
                    class="justify-start"
                    onclick={() => {
                        projectId = p.id;
                        editorOpen = false;
                        projectDrawer = false;
                    }}
                >
                    <ProjectGlyph icon={p.icon} />{p.name}{#if projectId === p.id}<Check />{/if}
                </Button>{/each}<Button
                variant="ghost"
                onclick={() => {
                    projectDrawer = false;
                    projectsOpen = true;
                }}
            >
                <Plus />New project
            </Button>
        </div>
    </Drawer.Content>
</Drawer.Root>
<Dialog.Root bind:open={deletingProject}>
    <Dialog.Content>
        <Dialog.Header>
            <Dialog.Title>Delete {selected?.name}?</Dialog.Title><Dialog.Description>
                All tasks in this project will move to Inbox. This removes the project and its tags.
            </Dialog.Description>
        </Dialog.Header><Dialog.Footer>
            <Button variant="ghost" onclick={() => (deletingProject = false)}>Cancel</Button><Button
                variant="destructive"
                disabled={busy}
                onclick={async () => {
                    if (selected && (await mutate(() => commands.deleteProject(selected!.id)))) {
                        projectId = projects.find((p) => p.name === 'Inbox')?.id ?? null;
                        deletingProject = false;
                    }
                }}
            >
                Delete project
            </Button>
        </Dialog.Footer>
    </Dialog.Content>
</Dialog.Root>
