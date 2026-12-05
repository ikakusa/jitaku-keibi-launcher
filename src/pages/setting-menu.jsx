import { useState, useEffect, useContext } from "react";
import { Root, Child } from "./page-components";
import * as Globals from "../globals";

function Divider() {
    return <hr className="mx-0.5"></hr>
}

function SettingItem({ title, children }) {
    return <div className="flex w-full flex-col justify-between gap-1 h-auto">
        <h1 className="text-[1.25rem] pb-1">{title}</h1>
        {children}
    </div>
}

function CopyText({ title, text }) {
    const [copied, setCopied] = useState(false);

    const handleCopy = () => {
        navigator.clipboard.writeText(text);
        setCopied(true);
        setTimeout(() => {
            setCopied(false);
        }, 1500);
    };

    return (
        <div className="flex flex-row justify-between">
            <div className="flex flex-row items-center gap-5">
                <h2 className="text-[0.95rem] min-w-[15vw] max-w-[15vw]">{title}</h2>
                <a onClick={handleCopy} className="ml-2 cursor-pointer">
                    {text}
                </a>
            </div>
            <a className={`mr-1 text-[0.95rem] copied-text ${copied ? "visible" : ""}`}>
                Copied
            </a>
        </div>
    );
}

function SettingMenu() {
    const context = useContext(Globals.PageContext);
    const config = context.config.config;
    return <Root>
        <h1 className="text-[1.85rem] ml-1">設定</h1>
        <Child className="min-h-[35vh] w-full">
            <div className="flex flex-col w-full gap-2.5 items-start m-2.5 ml-3.5">
                <SettingItem title="バージョン">
                    <div className="flex flex-col gap-4">
                        <h2 className="ml-2">{config.version}</h2>
                        <Divider />
                    </div>
                </SettingItem>

                <SettingItem title="保存先">
                    <div className="save-path-setting flex flex-col gap-2">
                        <CopyText title={"ルート"} text={config.appdata} />
                        <CopyText title={"インスタンス"} text={config.appdata + "\\instances"} />
                    </div>
                </SettingItem>
            </div>
        </Child>
    </Root>
}

export default SettingMenu;