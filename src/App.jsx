import { useEffect, useState, createContext, useContext } from "react";
import { createPortal } from "react-dom";
import reactLogo from "./assets/react.svg";
import { listen } from '@tauri-apps/api/event';
import { invoke } from "@tauri-apps/api/core";
import "./app.style.css";
import LightFilled from "./iconify/light-filled";
import DarkFilled from "./iconify/dark-filled";
import SettingFilled from "./iconify/setting-filled";
import PlayFilled from "./iconify/play-filled"
import ServerFilled from "./iconify/server-filled"
import ExtensionFilled from "./iconify/extension-filled"
import { PageView } from "./page";
import * as Globals from "./globals";
import { openUrl } from "@tauri-apps/plugin-opener";

function Header({ title, IconComponent, index }) {
    const { page } = useContext(Globals.PageContext);
    return <div onClick={() => { if (page !== index) page.setPage(index) }} className="no-select header-item hover:text-button-active flex flex-col items-center justify-center gap-20 w-[30.5%] hover:bg-button">
        <div className="flex flex-row gap-2 items-center">
            <button className="flex gap-2">
                <IconComponent />
                <span className="text-[1.15em] mt-px">{title}</span>
            </button>
        </div>
    </div>
}

function IconButton({ Icon, callback }) {
    return <button onClick={callback} className="rounded-xl button-bg size-12 hover:bg-button">
        <div className="flex justify-center icon">
            <Icon />
        </div>
    </button>
}

function Overlay() {
    const {
        needUpdate: {
            needUpdate,
            setNeedUpdate
        },
        version: {
            version,
            setVersion
        },
        download: {
            download,
            setDownload
        },
        downloadSize: {
            downloadSize,
            setDownloadSize
        },
        downloadState: {
            downloadState,
            setDownloadState
        },
        dlError: {
            dlError,
            setDlError
        }
    } = useContext(Globals.PageContext);

    return <div className="flex flex-col justify-center items-center overlay z-99999 w-screen h-screen" onClick={(e) => { e.stopPropagation(); }}>
        <div className="flex flex-col gap-3 justify-center items-center mb-[10vh]">
            <h1 className="text-[1.75rem]">新しいランチャーのバージョンが見つかりました</h1>
            <h1>バージョン: {version}</h1>
            {dlError && <h1>ダウンロード中にエラーが発生しました 管理者に問い合わせてください</h1>}
            {!dlError && downloadState === "待機中" && <h1>ダウンロード待機中</h1>}
            {!dlError && downloadState === "ダウンロード中" && <h1>ダウンロード中 ({download}/{downloadSize})</h1>}
            {!dlError && downloadState === "ダウンロード終了" && <h1>ダウンロード終了</h1>}
        </div>
    </div>
}

function AccountItem({ current, account, index, total }) {
    return <div className="flex flex-col">
        <div className="flex items-center flex-row gap-4">
            <h1 className="text-[1.35rem] text-button-active">{account.username}</h1>
            {
                current.uuid === account.uuid &&
                <div className="rounded-[0.4rem] text-white bg-button-active">
                    <h1 className="text-[0.7rem] mx-1">現在</h1>
                </div>
            }
        </div>
        <h1 className="text-[0.85rem] text-gray-500">{account.uuid}</h1>
    </div>
}

function AccountOverlay({ overlay }) {
    const accounts = overlay.accountList;
    const account = overlay.account;
    const loginFunc = overlay.loginFunc;

    const [uri, setUri] = useState(undefined);
    const [code, setCode] = useState(undefined);

    useEffect(() => {
        let unlistenFn = null;
        async function loginListener() {
            const unlisten = await listen('msa-device-code', (event) => {
                setUri(event.payload.verification_uri);
                setCode(event.payload.user_code);
            });
            unlistenFn = unlisten;
        }

        let unlistenFn2 = null;
        async function finishLoginListener() {
            const unlisten = await listen('msa-login-finish', (event) => {
                setUri(undefined);
                setCode(undefined);
            });
            unlistenFn2 = unlisten;
        }

        loginListener();
        finishLoginListener();
        return (() => {
            unlistenFn?.();
            unlistenFn2?.();
        });
    }, []);

    return createPortal(<div onClick={(e) => { overlay.setIsOpen(false); }} className="mod-overlay fixed inset-0 z-99999 flex h-[120vh] w-screen items-center justify-center bg-[#00000090]">
        <div onClick={(e) => e.stopPropagation()} className="mb-10 flex flex-col rounded-xl w-[40vw] max-h-[65vh] bg-header">
            <div className="flex flex-col m-4 overflow-auto scrollbar-none gap-4">
                <div className="flex flex-col gap-2">
                    <div onClick={() => {
                        loginFunc();
                    }} className="flex justify-center cursor-pointer text-center w-35 rounded-[0.65rem] bg-button-active hover:bg-[#29ce9a]">
                        <button className="cursor-pointer m-3.5 mx-2.5 text-[1rem] text-white">{"アカウント追加"}</button>
                    </div>
                    {
                        code && uri &&
                        <p className="[&_a]:cursor-pointer [&_a]:text-sky-600 [&_a]:dark:text-sky-400 [&_a]:hover:text-sky-500"><a onClick={async () => { await openUrl(uri); }}>{uri}</a> にアクセスしてコード <a onClick={(() => navigator.clipboard.writeText(code))}>{code}</a> を入力してください</p>
                    }
                </div>
                {accounts.map((acc, i) => {
                    return <AccountItem current={account} account={acc} index={i} total={accounts.length} />
                })}
            </div>
        </div>
    </div>, document.querySelector(".page-item"));
}

function AccountInfo({ login, account }) {
    const [isOpenOverlay, setIsOpen] = useState(false);
    const loginFunc = login.loginFunc;
    const setLoginFunc = login.setLoginFunc;
    return <div className="flex items-center account-info mr-5 text-[#4dad8f] hover:text-[#19f5af] cursor-pointer">
        {isOpenOverlay && <AccountOverlay overlay={{ loginFunc: loginFunc, account: account.account, accountList: account.accountList, setIsOpen: setIsOpen }} />}
        <h1 onClick={(() => setIsOpen(true))} className="text-[1.15rem] ">{account.account ? account.account.username : "クリックしてログイン"}</h1>
    </div>;
}

function App() {
    const [servers, setServers] = useState({});

    const [appDataPath, setAppDataPath] = useState("");
    const [config, setConfig] = useState({});

    const [dlError, setDlError] = useState(false);

    const [needUpdate, setNeedUpdate] = useState(false);
    const [version, setVersion] = useState("不明");
    const [download, setDownload] = useState(0);
    const [downloadSize, setDownloadSize] = useState(0);
    const [downloadState, setDownloadState] = useState("待機中");

    const [page, setPage] = useState(Globals.PAGES.PLAY);
    const [isDark, setIsDark] = useState(() => {
        const saved = localStorage.getItem("theme");
        if (saved) return saved === "dark";
        return true;
    });

    const [accountList, setAccountList] = useState(undefined);
    const [account, setAccount] = useState(undefined);

    const [loginFunc, setLoginFunc] = useState(undefined);

    const [ installing, setInstalling ] = useState({ installing: false, version: "", server_id: "" });

    //ロード時
    useEffect(() => {
        const interval = setInterval(() => {
            Globals.runUpdate({ setNeedUpdate, setVersion, setDownload, setDownloadSize, setDownloadState, setDlError });
        }, 10000);
        async function getAppdata() {
            setAppDataPath(await invoke("get_appdata_path"));
        }
        getAppdata();

        async function getAppdata() {
            setConfig(await invoke("get_config"));
        }
        getAppdata();

        async function getServers() {
            setServers(await invoke("get_active_servers"));
        }
        getServers();
        const interval2 = setInterval(async () => {
            getServers();
        }, 15000);

        //loGginnnnn
        async function runLogin() {
            await invoke("add_microsoft_account");
        }
        setLoginFunc(() => () => { runLogin(); });

        async function getActiveAccount() {
            setAccount(await invoke("get_active_account"));
        }

        async function getAccountList() {
            setAccountList(await invoke("list_accounts"));
        }

        const accountCheck = setInterval(() => {
            getActiveAccount();
            getAccountList();
        }, 5000);
        getActiveAccount();
        getAccountList();

        return () => {
            clearInterval(interval);
            clearInterval(interval2);
            clearInterval(accountCheck);
        };
    }, []);

    const contextData = {
        page: { page, setPage },
        appdata: { appDataPath, setAppDataPath },
        config: { config, setConfig },
        needUpdate: { needUpdate, setNeedUpdate },
        version: { version, setVersion },
        download: { download, setDownload },
        downloadState: { downloadState, setDownloadState },
        downloadSize: { downloadSize, setDownloadSize },
        dlError: { dlError, setDlError },
        installing: { installing, setInstalling }
    }

    useEffect(() => {
        const html = document.documentElement;
        if (isDark) {
            html.classList.add("dark");
            localStorage.setItem("theme", "dark");
        } else {
            html.classList.remove("dark");
            localStorage.setItem("theme", "light");
        }
    }, [isDark]);

    useEffect(() => {
        const items = document.documentElement.querySelectorAll(".header-item");
        items.forEach((item, i) => { if (page !== i) item.classList.remove("text-button-active"); });
        items[page]?.classList.add("text-button-active");
    }, [page]);

    const toggleTheme = () => {
        setIsDark((prev) => !prev);
    };

    return (
        <Globals.ServersContext value={{ servers, setServers }}>
            <Globals.PageContext value={contextData}>
                <main className="container font-sans h-full w-full">
                    {needUpdate && <Overlay />}
                    {!needUpdate &&
                        <div className="flex flex-col row w-dvw h-full  min-h-0 overflow-y-auto scrollbar-none shrink-0">
                            {/* ヘッダー部分 */}
                            <div className="flex items-center justify-between header h-[4.5em] bg-header">
                                {/*  */}
                                <div className="flex h-full w-full">
                                    <Header title={"プレイ"} IconComponent={PlayFilled} index={0} />
                                </div>

                                <div className="flex mr-5 justify-end flex-row gap-[7.5] w-[65.5%]">
                                    <div className="flex mr-5 flex-row gap-[7.5]">
                                        <AccountInfo Icon={undefined} callback={() => { }} login={{ loginFunc, setLoginFunc }} account={{ account, accountList }} />
                                        <IconButton Icon={isDark ? LightFilled : DarkFilled} callback={toggleTheme} />
                                        <IconButton Icon={SettingFilled} callback={() => { if (page !== 3) contextData.page.setPage(3) }} />
                                    </div>
                                </div>
                            </div>

                            {/* 下のその他メニュー */}
                            <div page={page} className="page-item flex-1 min-h-0 m-[1em]">
                                <PageView />
                            </div>
                        </div>
                    }
                </main>
            </Globals.PageContext>
        </Globals.ServersContext>
    );
}

export default App;