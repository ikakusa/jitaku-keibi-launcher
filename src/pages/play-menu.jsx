import { useState, useEffect, useContext } from "react";
import { Root, Child } from "./page-components";
import * as Globals from "../globals";
import { invoke } from "@tauri-apps/api/core";
import { createPortal } from "react-dom";
import Markdown from 'react-markdown';
import remarkGfm from 'remark-gfm';
import { openUrl } from '@tauri-apps/plugin-opener';
import { listen } from "@tauri-apps/api/event";
import { progress } from "framer-motion";

function ModItem({ mod, index, total, mod_installed }) {
    const [installed, setInstalled] = useState(false);

    useEffect(() => {

    }, []);

    return <div className="flex flex-col gap-1">
        <div className="flex items-center flex-row gap-2">
            <h1 className="text-[1.35rem] text-button-active hover:text-[#29ce9a] cursor-pointer" onClick={async () => { await openUrl(mod.link); }}>{mod.name}</h1>
            <h1>-</h1>
            <h1>{mod.version}</h1>
            {mod.required && <div className="rounded-[0.3rem] flex flex-row bg-[#29ce9a]">
                <h1 className="text-[0.7rem] mx-1">必須</h1>
            </div>}

            {<div className={`rounded-[0.3rem] flex lex-row ${mod_installed ? "bg-[#29ce9a] text-white" : "bg-[#504d4d] text-[#c7c4c4]"}`}>
                <h1 className="text-[0.65rem] mx-1">{mod_installed ? "インストール済み" : "未インストール"}</h1>
            </div>}
        </div>
        <article className="text-[0.95rem]">
            <Markdown remarkPlugins={[remarkGfm]} components={{
                a: ({ href, children, ...props }) => {
                    const isExternal = href?.startsWith('http');

                    return (
                        <a
                            href={href}
                            target={isExternal ? '_blank' : undefined}
                            onClick={async (e) => { e.stopPropagation(); await openUrl(href) }}
                            className="text-sky-600 dark:text-sky-400 font-medium underline decoration-sky-300 underline-offset-4 hover:text-sky-500 transition-colors"
                            {...props}
                        >
                            {children}
                            {isExternal && <span className="ml-0.5 text-xs">↗</span>}
                        </a>
                    );
                },
            }}>{mod.description}</Markdown>
        </article>
        {index !== total - 1 && <hr className="mt-4"></hr>}
    </div>
}

function ModsOverlay({ overlay }) {
    const game = overlay.detailServer;
    return createPortal(<div onClick={(e) => { overlay.setDetailServer(undefined); overlay.setOpenOverlay(false); }} className="mod-overlay fixed inset-0 z-99999 flex h-[120vh] w-screen items-center justify-center bg-[#00000090]">
        <div onClick={(e) => e.stopPropagation()} className="mb-10 flex flex-col rounded-xl w-[65vw] h-[85vh] bg-header">
            <div className="flex flex-col m-4 overflow-auto scrollbar-none gap-4">
                {
                    game.mods.map((mod, i) => {
                    return <ModItem mod={mod} index={i} total={game.mods} mod_installed={overlay.installedMods.some(m => { return decodeURIComponent(mod.url).endsWith(m.name) })} />
                })}
            </div>
        </div>
    </div>, document.querySelector(".page-item"));
}

function getActionButtonLabel(
    isInstalling,
    installed,
    needUpdate
) {
    if (isInstalling) return "インストール中";
    if (!installed) return "インスタンス追加";
    if (needUpdate) return "更新";
    return "プレイ";
}

function ServerItem({ server, game, overlay, progressState }) {
    const [installed, setInstalled] = useState(false);
    const [needUpdate, setNeedUpdate] = useState(false);
    const context = useContext(Globals.PageContext);
    const { installing, setInstalling } = context.installing;

    useEffect(() => {
        let isMounted = true;
        async function getInstanceInstalled() {
            const loader = game.loader.split(" ");
            const res = await invoke("is_instance_installed", { server: game });
            const res2 = await invoke("need_update", { server: game, version: `${loader[0].toLowerCase()}::${game.version}-${loader[1]}` });
            if (isMounted) {
                setInstalled(res);
                let updateState = false;
                if ((await invoke("get_installed_mods", { server: game })).length !== game.mods.length) {
                    updateState = true;
                } else {
                    updateState = res2;
                }

                setNeedUpdate(updateState);
            }
        }

        getInstanceInstalled();
        const interval = setInterval(getInstanceInstalled, 500);

        return () => {
            isMounted = false;
            clearInterval(interval);
        };
    }, [game]);
    return <div className="m-3 flex flex-row w-full justify-between">
        <div className="flex flex-col gap-2">
            <div className="flex items-center flex-row gap-3">
                <h1 className="text-[1.35rem]">
                    {server.name}
                </h1>
                <h1>-</h1>
                <h1 className={game.status === "online" ? "text-button-active" : "text-red-400"}>{game.status === "online" ? "オンライン" : "オフライン"}</h1>
            </div>
            <h1>
                {game.game} {game.version} - {game.loader}
            </h1>
            <h1>
                プレイヤー {game.players} / {game.capacity}
            </h1>
            <div className="flex items-center gap-3 flex-row">
                <h1>
                    {game.mods.length}個のMod
                </h1>
                <a className="cursor-pointer text-gray-500 hover:text-button-active" onClick={async () => { overlay.setDetailServer(game); overlay.setInstalledMods(await invoke("get_installed_mods", { server: game })); overlay.setOpenOverlay(true); }}>詳細</a>
            </div>
        </div>
        <div className="flex flex-col items-end mt-2 mr-2 w-64">
            <div onClick={async () => {
                const loader = game.loader.split(" ");
                if (installing.installing) return;
                if (!installed || needUpdate) {
                    try {
                        await invoke("download_instance", {
                            instanceId: game.id, version: `${loader[0].toLowerCase()}::${game.version}-${loader[1]}`, pack: game.pack, serverName: game.address, serverAddress: game.address
                        });
                    } catch (e) {
                        setInstalling({ installing: false, version: undefined, server_id: undefined });
                    }
                } else {
                    console.log("launch");
                    await invoke("launch_instance", { instanceId: game.id, version: `${loader[0].toLowerCase()}::${game.version}-${loader[1]}`, accountUuid: (await invoke("get_active_account")).uuid, serverName: game.address, serverAddress: game.address });
                }
            }} className="cursor-pointer rounded-[0.65rem] bg-button-active hover:bg-[#29ce9a] w-fit shrink-0">
                <button disabled={installing.installing || (installed && !needUpdate)} className="cursor-pointer m-3.5 mx-5.5 text-[1.1rem] text-white">{
                    getActionButtonLabel(installing.installing, installed, needUpdate)
                }</button>
            </div>
            {installing.installing && <p className="w-100 text-gray-600 text-[0.85rem] wrap-anywhere text-right overflow-clip h-10">{progressState ?? ""}</p>}
        </div>
    </div>

}

function PlayMenu() {
    const serverContext = useContext(Globals.ServersContext);
    const servers = serverContext.servers;

    const [detailServer, setDetailServer] = useState(undefined);
    const [installedMods, setInstalledMods] = useState(undefined);
    const [openOverlay, setOpenOverlay] = useState(false);

    const [progressState, setProgressState] = useState(undefined);

    const context = useContext(Globals.PageContext);
    const { installing, setInstalling } = context.installing;

    useEffect(() => {
        let isMounted = true;
        let unlistenMsg = null;
        let unlistenProg = null;
        let unlistenFinish = null;

        async function setupListeners() {
            const u1 = await listen('pmc-message', (event) => {
                const p = event.payload;
                setInstalling({ installing: true, version: p.version, server_id: p.server_id });
            });
            if (isMounted) unlistenMsg = u1; else u1();

            const u2 = await listen('pmc-progress', (event) => {
                setProgressState(event.payload);
            });
            if (isMounted) unlistenProg = u2; else u2();

            const u3 = await listen('pmc-download-finish', () => {
                setInstalling({ installing: false, version: undefined, server_id: undefined });
                setProgressState(undefined);
                console.log("instance download finish");
            });
            if (isMounted) unlistenFinish = u3; else u3();
        }

        setupListeners();

        return () => {
            isMounted = false;
            unlistenMsg?.();
            unlistenProg?.();
            unlistenFinish?.();
        };
    }, [setInstalling]);

    return <>
        {openOverlay && detailServer !== undefined && <ModsOverlay overlay={{ detailServer, installedMods, setDetailServer, setOpenOverlay }} />}
        <Root>
            <Child>
                {
                    servers?.server?.games?.map((game) => {
                        game.mods = game.mods.filter(mod => mod.side !== "server");
                        return <ServerItem server={servers.server} game={game} overlay={{ setInstalledMods, setDetailServer, setOpenOverlay }} progressState={progressState} />
                    })
                }
            </Child>
        </Root>
    </>
}

export default PlayMenu;