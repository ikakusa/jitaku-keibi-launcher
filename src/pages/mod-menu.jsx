import { useState, useEffect, useContext } from "react";
import { Child, Root } from "./page-components";

function ModMenu() {
    return <Root>
        <Child>
            <div className="flex m-3">
                <p>Mod</p>
            </div>
        </Child>
    </Root>
}

export default ModMenu;