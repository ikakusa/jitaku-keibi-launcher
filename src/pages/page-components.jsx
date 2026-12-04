import clsx from 'clsx';
import { twMerge } from 'tailwind-merge';

export function Child({ className, children }) {
    return <div className={twMerge(clsx("flex rounded-xl first-panel w-full bg-header shrink-0", className))}>{children}</div>
}

export function Root({ className, children }) {
    return <div className={twMerge(clsx("flex flex-col main-container w-full gap-4 wrap-anywhere", className))}>{children}</div>
}