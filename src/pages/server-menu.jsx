import { useState, useEffect, useContext } from "react";
import { Root, Child } from "./page-components";

function ServerMenu() {
    return <Root>
        <Child>
            <div className="flex m-3">
                <p>Server</p>
            </div>
        </Child>
    </Root>
}

export default ServerMenu;