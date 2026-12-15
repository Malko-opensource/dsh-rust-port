<script>
import css from "../../../../../../../ported/packages/client/ui-trajectory/src/client/TrajectoryTurnHeader.module.css";
import { COLUMN_LABEL_KEYS } from "./values.js";
import {createAttachmentKey as newAttachmentKey} from "svelte/attachments";
const classAttachment = newAttachmentKey();
function keepEmptyClass(node){node.setAttribute("class", "");}
function classAttributes(value){return {class: value, [classAttachment]: value === "" ? keepEmptyClass : undefined};}
function attributeValue(name,value){
  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;
  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;
  if(name==="src" && value==="") return undefined;
  return String(value);
}
let { turn, t } = $props();
</script>

<div {...classAttributes(attributeValue("className", css.root))}><div {...classAttributes(attributeValue("className", css.inner))}><span {...classAttributes(attributeValue("className", css.title))}>{t('turn.label', { turn })}</span><div {...classAttributes(attributeValue("className", css.columns))} aria-hidden={"true"}>{#each COLUMN_LABEL_KEYS as key ("" + key)}<span {...classAttributes(attributeValue("className", css.column))}>{t(key)}</span>{/each}</div></div></div>
