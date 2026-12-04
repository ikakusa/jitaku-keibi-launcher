import { createContext } from "react";

export const PAGES = Object.freeze({
    PLAY: 0,
    SERVERS: 1,
    MOD: 2,
    SETTING: 3
});

export const DEFAULT_CONTEXT_DATA = {}

export const PageContext = createContext(DEFAULT_CONTEXT_DATA);