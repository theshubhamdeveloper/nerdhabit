<script lang="ts">
    import { onMount } from "svelte";
    import { isTauri } from "@tauri-apps/api/core";
    import { Button } from "#lib/components/ui/button/index.js";
    import * as Card from "#lib/components/ui/card/index.js";
    import * as ToggleGroup from "#lib/components/ui/toggle-group/index.js";
    import { commands, type DatabaseStatus } from "#lib/bindings.js";
    import { defaultTheme, isThemeId, themes, type ThemeId } from "#lib/themes.js";

    let isDesktop = $state(false);
    let isLoading = $state(false);
    let status = $state<DatabaseStatus | null>(null);
    let error = $state<string | null>(null);
    let selectedTheme = $state<ThemeId>(defaultTheme);
    let hasLoadedTheme = $state(false);

    $effect(() => {
        if (!hasLoadedTheme || typeof document === "undefined") return;

        document.documentElement.dataset.theme = selectedTheme;
        localStorage.setItem("nerdhabit-theme", selectedTheme);
    });

    async function loadDatabaseStatus() {
        isLoading = true;
        error = null;

        try {
            status = await commands.databaseStatus();
        } catch (cause) {
            error = cause instanceof Error ? cause.message : String(cause);
        } finally {
            isLoading = false;
        }
    }

    onMount(() => {
        const savedTheme = localStorage.getItem("nerdhabit-theme");
        selectedTheme = isThemeId(savedTheme) ? savedTheme : defaultTheme;
        hasLoadedTheme = true;

        isDesktop = isTauri();
        if (isDesktop) void loadDatabaseStatus();
    });
</script>

<main class="mx-auto flex min-h-screen max-w-2xl flex-col justify-center gap-8 p-6">
    <header class="flex flex-col gap-2">
        <p class="text-sm font-medium text-muted-foreground">Where did the day go?</p>
        <h1 class="text-3xl font-semibold tracking-tight">Nerdhabit</h1>
        <p class="text-muted-foreground">A life tracker that cares about the whole day.</p>
    </header>

    <Card.Root>
        <Card.Header>
            <Card.Title>Theme</Card.Title>
            <Card.Description>Pick a focused color palette. Your choice is saved on this device.</Card.Description>
        </Card.Header>
        <Card.Content>
            <ToggleGroup.Root
                type="single"
                bind:value={selectedTheme}
                variant="outline"
                spacing={2}
                class="flex w-full flex-wrap gap-2"
                aria-label="Color themes"
            >
                {#each themes as theme}
                    <ToggleGroup.Item value={theme.id} aria-label={`Use ${theme.name} theme`}>
                        <span class="flex gap-0.5" aria-hidden="true">
                            {#each theme.swatches as color}
                                <span class="size-2 rounded-full" style:background={color}></span>
                            {/each}
                        </span>
                        {theme.name}
                    </ToggleGroup.Item>
                {/each}
            </ToggleGroup.Root>
        </Card.Content>
    </Card.Root>

    <Card.Root>
        <Card.Header>
            <Card.Title>Local database</Card.Title>
            <Card.Description>SQLite status from a native Rust command, typed with Tauri Specta.</Card.Description>
        </Card.Header>
        <Card.Content class="flex flex-col gap-4">

            {#if !isDesktop}
                <p class="text-sm text-muted-foreground">
                    The database is available when running the desktop app with <code>bun run tauri:dev</code>.
                </p>
            {:else if error}
                <p class="text-sm text-destructive" role="alert">{error}</p>
            {:else if status}
                <dl class="grid gap-3 text-sm sm:grid-cols-2" aria-live="polite">
                    <div class="flex flex-col gap-1">
                        <dt class="text-muted-foreground">SQLite version</dt>
                        <dd class="font-medium">{status.sqlite_version}</dd>
                    </div>
                    <div class="flex flex-col gap-1">
                        <dt class="text-muted-foreground">Schema version</dt>
                        <dd class="font-medium">{status.schema_version}</dd>
                    </div>
                </dl>
            {:else}
                <p class="text-sm text-muted-foreground" aria-live="polite">
                    {isLoading ? "Connecting to SQLite…" : "Database status is not loaded."}
                </p>
            {/if}

            <div>
                <Button onclick={loadDatabaseStatus} disabled={!isDesktop || isLoading}>
                    {isLoading ? "Checking…" : "Refresh status"}
                </Button>
            </div>
        </Card.Content>
    </Card.Root>
</main>
