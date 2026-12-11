import {untrack} from "svelte";
import {startOfLocalDay,msUntilNextLocalMidnight} from "../client-modules/packages/client/ui-chat/src/client/chat/message-chrome.js";
export function useCalendarDay() {
let day = $state.raw((() => startOfLocalDay(Date.now()))());
function setDay(next) { day = typeof next==="function" ? next(day) : next; }
$effect(() => {  return untrack(() => {
        let timer;
        const arm = () => {
            const now = Date.now();
            setDay(startOfLocalDay(now));
            timer = setTimeout(arm, msUntilNextLocalMidnight(now));
        };
        timer = setTimeout(arm, msUntilNextLocalMidnight(Date.now()));
        return () => { clearTimeout(timer); };
    }); });
return () => day;
}
