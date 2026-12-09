export const themes = [
    { id: 'serika', name: 'Serika', swatches: ['#323437', '#e2b714', '#d1d0c5'] },
    {
        id: 'catppuccin',
        name: 'Catppuccin Mocha',
        swatches: ['#1e1e2e', '#cba6f7', '#cdd6f4'],
    },
    {
        id: 'gruvbox',
        name: 'Gruvbox Dark',
        swatches: ['#282828', '#fe8019', '#ebdbb2'],
    },
    {
        id: 'github',
        name: 'GitHub Dark',
        swatches: ['#0d1117', '#2f81f7', '#e6edf3'],
    },
    {
        id: 'dracula',
        name: 'Dracula',
        swatches: ['#282a36', '#bd93f9', '#f8f8f2'],
    },
] as const;

export type ThemeId = (typeof themes)[number]['id'];

export const defaultTheme: ThemeId = 'catppuccin';

export function isThemeId(value: string | null): value is ThemeId {
    return themes.some((theme) => theme.id === value);
}
