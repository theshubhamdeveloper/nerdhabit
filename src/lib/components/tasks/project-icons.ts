import {
    Folder,
    Inbox,
    BookOpen,
    Briefcase,
    House,
    Heart,
    GraduationCap,
    Code,
    Star,
    Music,
    Dumbbell,
    Plane,
} from '@lucide/svelte';
export const projectIcons = {
    folder: Folder,
    inbox: Inbox,
    book: BookOpen,
    work: Briefcase,
    home: House,
    heart: Heart,
    study: GraduationCap,
    code: Code,
    star: Star,
    music: Music,
    fitness: Dumbbell,
    travel: Plane,
};
export function projectIcon(icon?: string) {
    return projectIcons[icon as keyof typeof projectIcons] ?? Folder;
}
