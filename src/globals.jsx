import { createContext, useContext } from "react";
import { check } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';

export const PAGES = Object.freeze({
    PLAY: 0,
    SERVERS: 1,
    MOD: 2,
    SETTING: 3
});

export const DEFAULT_CONTEXT_DATA = {}

export const PageContext = createContext(DEFAULT_CONTEXT_DATA);
export const ServersContext = createContext({});

/**
 * 
 * @param {boolean} param0 
 * @returns 
 */
export async function runUpdate({ setNeedUpdate, setVersion, setDownload, setDownloadSize, setDownloadState, setDlError }) {
    const update = await check();
    let error = false;
    if (update) {
        setDownloadState("待機中");
        setNeedUpdate(true);
        setVersion(update.version);
        console.log(
            `found update ${update.version} from ${update.date} with notes ${update.body}`
        );
        let downloaded = 0;
        let contentLength = 0;

        setTimeout(async () => {
            await update.downloadAndInstall((event) => {
                switch (event.event) {
                    case 'Started':
                        contentLength = event.data.contentLength;
                        console.log(`started downloading ${event.data.contentLength} bytes`);
                        setDownload(0);
                        setDownloadSize(event.data.contentLength);
                        setDownloadState("ダウンロード中")
                        break;
                    case 'Progress':
                        downloaded += event.data.chunkLength;
                        console.log(`downloaded ${downloaded} from ${contentLength}`);
                        setDownload(downloaded);
                        break;
                    case 'Finished':
                        console.log('download finished');
                        setDownloadState("ダウンロード終了")
                        break;
                }
            }).catch((e) => {
                console.log("an error occurred on download",e)
                error = true;
                setDlError(true);
            });

            if (!error) {
                console.log('update installed');
                await relaunch();
            }
        }, 1500);
    }
}