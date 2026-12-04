import { useState, useEffect, useContext } from "react";
import * as Globals from "../globals";
import { Child, Root } from "./page-components";

function PlayMenu() {
    const context = useContext(Globals.PageContext);
    return <Root>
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
    </Root>
}

export default PlayMenu;