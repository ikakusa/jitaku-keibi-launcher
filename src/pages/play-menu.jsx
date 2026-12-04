import { useState, useEffect, useContext } from "react";
import * as Globals from "../globals";

function Child({ children }) {
    return <div className="flex rounded-xl first-panel w-full h-[35vh] bg-header shrink-0">{children}</div>
}

function PlayMenu() {
    const context = useContext(Globals.PageContext);
    return <div className="flex flex-col main-container w-full gap-4">
        <Child>
            <div className="flex m-3">
                <p>daitai 7 wari hidarino japanese</p>
            </div>
        </Child>

        <Child>
            <div className="flex m-3">
                <p>daitai 7 wari hidarino japanese</p>
            </div>
        </Child>
    </div>
}

export default PlayMenu;