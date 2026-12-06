// ==========================================
// Imports
// ==========================================

import { useEffect, useState, useContext } from "react";
import { createPortal } from "react-dom";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";

import "./app.style.css";

import LightFilled from "./iconify/light-filled";
import DarkFilled from "./iconify/dark-filled";
import SettingFilled from "./iconify/setting-filled";
import PlayFilled from "./iconify/play-filled";

import { PageView } from "./page";
import * as Globals from "./globals";


// ==========================================
// Header
// ==========================================

function Header({ title, IconComponent, index }) {
    const { page } = useContext(Globals.PageContext);

    return (
        <div
            onClick={() => {
                if (page.page !== index) {
                    page.setPage(index);
                }
            }}
            className="no-select header-item hover:text-button-active flex flex-col items-center justify-center gap-20 w-[30.5%] hover:bg-button"
        >
            <button className="flex gap-2">
                <IconComponent />
                <span className="text-[1.15em] mt-px">
                    {title}
                </span>
            </button>
        </div>
    );
}


// ==========================================
// Icon Button
// ==========================================

function IconButton({ Icon, callback }) {
    return (
        <button
            onClick={callback}
            className="rounded-xl button-bg size-12 hover:bg-button"
        >
            <div className="flex justify-center icon">
                <Icon />
            </div>
        </button>
    );
}

// ==========================================
// Update Overlay
// ==========================================

function Overlay() {
    const {
        needUpdate: { needUpdate },
        version: { version },
        download: { download },
        downloadSize: { downloadSize },
        downloadState: { downloadState },
        dlError: { dlError },
    } = useContext(Globals.PageContext);

    if (!needUpdate) return null;

    return (
        <div className="flex flex-col justify-center items-center overlay z-99999 w-screen h-screen">
            <div className="flex flex-col gap-3 justify-center items-center mb-[10vh]">
                <h1 className="text-[1.75rem]">
                    新しいランチャーのバージョンが見つかりました
                </h1>
                <h1>
                    バージョン: {version}
                </h1>
                {dlError && (
                    <h1>
                        ダウンロード中にエラーが発生しました
                        管理者に問い合わせてください
                    </h1>
                )}
                {!dlError && (
                    <>
                        {downloadState === "待機中" && (
                            <h1>ダウンロード待機中</h1>
                        )}

                        {downloadState === "ダウンロード中" && (
                            <h1>
                                ダウンロード中 ({download}/{downloadSize})
                            </h1>
                        )}

                        {downloadState === "ダウンロード終了" && (
                            <h1>ダウンロード終了</h1>
                        )}
                    </>
                )}
            </div>
        </div>
    );
}


// ==========================================
// Account Item
// ==========================================

function AccountItem({ current, account }) {
    const isCurrent = current?.uuid === account.uuid;

    return (
        <div className="flex flex-col">
            <div className="flex items-center flex-row gap-4">
                <h1 className="text-[1.35rem] text-button-active">
                    {account.username}
                </h1>
                {isCurrent && (
                    <div className="rounded-[0.4rem] text-white bg-button-active">
                        <h1 className="text-[0.7rem] mx-1">
                            現在
                        </h1>
                    </div>
                )}
            </div>
            <h1 className="text-[0.85rem] text-gray-500">
                {account.uuid}
            </h1>
        </div>
    );
}


// ==========================================
// Account Overlay
// ==========================================

function AccountOverlay({ overlay }) {
    const {
        accountList,
        account,
        loginFunc,
        setIsOpen,
    } = overlay;

    const [uri, setUri] = useState(undefined);
    const [code, setCode] = useState(undefined);

    // Microsoftログインイベント
    useEffect(() => {
        let disposed = false;

        let unlistenDeviceCode;
        let unlistenLoginFinish;

        async function setupListeners() {
            const stopDeviceCode = await listen(
                "msa-device-code",
                (event) => {
                    setUri(event.payload.verification_uri);
                    setCode(event.payload.user_code);
                }
            );

            if (disposed) {
                stopDeviceCode();
            } else {
                unlistenDeviceCode = stopDeviceCode;
            }

            const stopLoginFinish = await listen(
                "msa-login-finish",
                () => {
                    setUri(undefined);
                    setCode(undefined);
                }
            );

            if (disposed) {
                stopLoginFinish();
            } else {
                unlistenLoginFinish = stopLoginFinish;
            }
        }
        setupListeners();
        return () => {
            disposed = true;
            unlistenDeviceCode?.();
            unlistenLoginFinish?.();
        };
    }, []);

    return createPortal(
        <div
            onClick={() => setIsOpen(false)}
            className="mod-overlay fixed inset-0 z-99999 flex h-[120vh] w-screen items-center justify-center bg-[#00000090]"
        >
            <div
                onClick={(e) => e.stopPropagation()}
                className="mb-10 flex flex-col rounded-xl w-[40vw] max-h-[65vh] bg-header"
            >
                <div className="flex flex-col m-4 overflow-auto scrollbar-none gap-4">
                    {/* アカウント追加 */}
                    <div className="flex flex-col gap-2">
                        <div
                            onClick={loginFunc}
                            className="flex justify-center cursor-pointer text-center w-35 rounded-[0.65rem] bg-button-active hover:bg-[#29ce9a]"
                        >
                            <button className="cursor-pointer m-3.5 mx-2.5 text-[1rem] text-white">
                                アカウント追加
                            </button>
                        </div>

                        {/* デバイスコード認証 */}

                        {code && uri && (
                            <p className="[&_a]:cursor-pointer [&_a]:text-sky-600 [&_a]:dark:text-sky-400 [&_a]:hover:text-sky-500">
                                <a onClick={() => openUrl(uri)}>
                                    {uri}
                                </a>
                                {" にアクセスしてコード "}
                                <a onClick={() => navigator.clipboard.writeText(code)}>
                                    {code}
                                </a>
                                {" を入力してください"}
                            </p>
                        )}
                    </div>

                    {/* アカウント一覧 */}
                    {(accountList ?? []).map((acc) => (
                        <AccountItem
                            key={acc.uuid}
                            current={account}
                            account={acc}
                        />
                    ))}
                </div>
            </div>
        </div>,
        document.querySelector(".page-item")
    );
}

// ==========================================
// Account Information
// ==========================================

function AccountInfo({ login, account }) {
    const [isOpenOverlay, setIsOpen] = useState(false);
    return (
        <div className="flex items-center account-info mr-5 text-[#4dad8f] hover:text-[#19f5af] cursor-pointer">
            {isOpenOverlay && (
                <AccountOverlay
                    overlay={{
                        loginFunc: login.loginFunc,
                        account: account.account,
                        accountList: account.accountList,
                        setIsOpen,
                    }}
                />
            )}

            <h1
                onClick={() => setIsOpen(true)}
                className="text-[1.15rem]"
            >
                {account.account
                    ? account.account.username
                    : "クリックしてログイン"}
            </h1>
        </div>
    );
}

// ==========================================
// Main Application
// ==========================================

function App() {
    // --------------------------------------
    // State
    // --------------------------------------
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
        return saved ? saved === "dark" : true;
    });

    const [accountList, setAccountList] = useState(undefined);
    const [account, setAccount] = useState(undefined);
    const [loginFunc, setLoginFunc] = useState(undefined);
    const [installing, setInstalling] = useState({
        installing: false,
        version: "",
        server_id: "",
    });

    // --------------------------------------
    // Context
    // --------------------------------------

    const contextData = {
        page: { page, setPage },
        appdata: {
            appDataPath,
            setAppDataPath,
        },
        config: {
            config,
            setConfig,
        },
        needUpdate: {
            needUpdate,
            setNeedUpdate,
        },
        version: {
            version,
            setVersion,
        },
        download: {
            download,
            setDownload,
        },
        downloadState: {
            downloadState,
            setDownloadState,
        },
        downloadSize: {
            downloadSize,
            setDownloadSize,
        },
        dlError: {
            dlError,
            setDlError,
        },
        installing: {
            installing,
            setInstalling,
        },
    };

    // --------------------------------------
    // Initialization
    // --------------------------------------

    useEffect(() => {
        let mounted = true;

        // アプリデータ保存先
        async function fetchAppDataPath() {
            const result = await invoke("get_appdata_path");

            if (mounted) {
                setAppDataPath(result);
            }
        }

        // 設定情報
        async function fetchConfig() {
            const result = await invoke("get_config");

            if (mounted) {
                setConfig(result);
            }
        }

        // サーバー一覧
        async function fetchServers() {
            const result = await invoke("get_active_servers");

            if (mounted) {
                setServers(result);
            }
        }

        // Microsoftアカウント追加
        async function runLogin() {
            await invoke("add_microsoft_account");
        }

        // 現在のアカウント
        async function fetchActiveAccount() {
            const result = await invoke("get_active_account");

            if (mounted) {
                setAccount(result);
            }
        }

        // アカウント一覧
        async function fetchAccountList() {
            const result = await invoke("list_accounts");

            if (mounted) {
                setAccountList(result);
            }
        }

        // 初期データ取得
        fetchAppDataPath();
        fetchConfig();
        fetchServers();

        fetchActiveAccount();
        fetchAccountList();

        setLoginFunc(() => runLogin);

        // 定期更新
        const updateInterval = setInterval(() => {
            Globals.runUpdate({
                setNeedUpdate,
                setVersion,
                setDownload,
                setDownloadSize,
                setDownloadState,
                setDlError,
            });
        }, 10000);

        const serverInterval = setInterval(
            fetchServers,
            15000
        );

        const accountInterval = setInterval(() => {
            fetchActiveAccount();
            fetchAccountList();
        }, 5000);

        // 起動時のアップデート確認
        Globals.runUpdate({
            setNeedUpdate,
            setVersion,
            setDownload,
            setDownloadSize,
            setDownloadState,
            setDlError,
        });
        // クリーンアップ
        return () => {
            mounted = false;
            clearInterval(updateInterval);
            clearInterval(serverInterval);
            clearInterval(accountInterval);
        };
    }, []);

    // --------------------------------------
    // Theme
    // --------------------------------------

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

    // テーマ切り替え
    const toggleTheme = () => {
        setIsDark((prev) => !prev);
    };

    // --------------------------------------
    // Page Selection
    // --------------------------------------

    useEffect(() => {
        const items = document.documentElement.querySelectorAll(
            ".header-item"
        );
        items.forEach((item, index) => {
            item.classList.toggle(
                "text-button-active",
                page === index
            );
        });
    }, [page]);

    // ======================================
    // Render
    // ======================================

    return (
        <Globals.ServersContext value={{
            servers,
            setServers,
        }}>
            <Globals.PageContext value={contextData}>
                <main className="container font-sans h-full w-full">
                    {/* アップデート画面 */}
                    {needUpdate && <Overlay />}
                    {!needUpdate && (
                        <div className="flex flex-col row w-dvw h-full min-h-0 overflow-y-auto scrollbar-none shrink-0">
                            {/* ヘッダー */}
                            <div className="flex items-center justify-between header h-[4.5em] bg-header">
                                {/* メニュー */}
                                <div className="flex h-full w-full">
                                    <Header
                                        title="プレイ"
                                        IconComponent={PlayFilled}
                                        index={0}
                                    />
                                </div>
                                {/* 右側の操作ボタン */}
                                <div className="flex mr-5 justify-end flex-row gap-[7.5] w-[65.5%]">
                                    <div className="flex mr-5 flex-row gap-[7.5]">
                                        {/* アカウント */}
                                        <AccountInfo
                                            login={{
                                                loginFunc,
                                                setLoginFunc,
                                            }}
                                            account={{
                                                account,
                                                accountList,
                                            }}
                                        />
                                        {/* テーマ変更 */}
                                        <IconButton
                                            Icon={isDark ? LightFilled : DarkFilled}
                                            callback={toggleTheme}
                                        />
                                        {/* 設定 */}
                                        <IconButton
                                            Icon={SettingFilled}
                                            callback={() => {
                                                if (page !== 3) {
                                                    setPage(3);
                                                }
                                            }}
                                        />
                                    </div>
                                </div>
                            </div>

                            {/* メインページ */}
                            <div className="page-item flex-1 min-h-0 m-[1em]">
                                <PageView />
                            </div>
                        </div>
                    )}
                </main>
            </Globals.PageContext>
        </Globals.ServersContext>
    );
}

// ==========================================
// Export
// ==========================================
export default App;