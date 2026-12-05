import { useContext } from "react";
import * as Globals from "./globals";
import PlayMenu from "./pages/play-menu";
import SettingMenu from "./pages/setting-menu";

export function PageView() {
    const { page: {page} } = useContext(Globals.PageContext);
    return <div className="flex w-full pb-5">
        {page === 0 ? <PlayMenu />: <></>}
        {page === 3 ? <SettingMenu /> : <></>}
    </div>
}