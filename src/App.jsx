import { useEffect, useState, createContext, useContext } from "react";
import reactLogo from "./assets/react.svg";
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

function Header({ title, IconComponent, index }) {
    const { page } = useContext(Globals.PageContext);
    return <div onClick={() => { if (page !== index) page.setPage(index) }} className="no-select header-item flex flex-col items-center justify-center gap-20 w-[17.5%] hover:bg-button">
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

function App() {
    const [appDataPath, setAppDataPath] = useState("");
    const [config, setConfig] = useState({});

    const [page, setPage] = useState(Globals.PAGES.PLAY);
    const [isDark, setIsDark] = useState(() => {
        const saved = localStorage.getItem("theme");
        if (saved) return saved === "dark";
        return true;
    });

    //ロード時
    useEffect(() => {
        async function getAppdata() {
            setAppDataPath(await invoke("get_appdata_path"));
        }
        getAppdata();

        async function getAppdata() {
            setConfig(await invoke("get_config"));
        }
        getAppdata();
    }, []);

    const contextData = {
        page: { page, setPage },
        appdata: { appDataPath, setAppDataPath },
        config: { config, setConfig }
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
        items.forEach((item, i) => { if (page !== i) item.classList.remove("active"); });
        items[page]?.classList.add("active");
    }, [page]);

    const toggleTheme = () => {
        setIsDark((prev) => !prev);
    };

    return (
        <Globals.PageContext value={contextData}>
            <main className="container font-sans h-full w-full">
                <div className="flex flex-col row w-dvw h-full  min-h-0 overflow-y-auto scrollbar-none shrink-0">
                    {/* ヘッダー部分 */}
                    <div className="flex items-center justify-between header h-[4.5em] bg-header">
                        {/*  */}
                        <div className="flex h-full w-full">
                            <Header title={"プレイ"} IconComponent={PlayFilled} index={0} />
                            <Header title={"鯖リスト"} IconComponent={ServerFilled} index={1} />
                            <Header title={"MOD管理"} IconComponent={ExtensionFilled} index={2} />
                        </div>

                        <div className="flex justify-around mr-5 flex-row gap-[7.5] w-[13.5%]">
                            <IconButton Icon={isDark ? LightFilled : DarkFilled} callback={toggleTheme} />
                            <IconButton Icon={SettingFilled} callback={() => { if (page !== 3) contextData.page.setPage(3) }} />
                        </div>
                    </div>

                    {/* 下のその他メニュー */}
                    <div page={page} className="page-item flex-1 min-h-0 m-[1em]">
                        <PageView />
                    </div>
                </div>
            </main>
        </Globals.PageContext>
    );
}

export default App;