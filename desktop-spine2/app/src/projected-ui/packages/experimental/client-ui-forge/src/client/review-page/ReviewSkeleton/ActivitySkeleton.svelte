<script>
import css from "../../../../../../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css";
import Row from "./Row.svelte";
import Fill from "./Fill.svelte";
import Lines from "./Lines.svelte";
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
</script>

<div {...classAttributes(attributeValue("className", css.activityLines))} aria-hidden={"true"} data-forge-review-skeleton={"activity"}><Row width={34} timed={true}></Row><Row width={52} timed={true}></Row><div {...classAttributes(attributeValue("className", css.activityComment))}><div {...classAttributes(attributeValue("className", css.activityCommentHead))}><Fill className={css.skeletonAvatar}></Fill><Fill className={css.skeletonBar} width={"96px"}></Fill></div><Lines widths={[94, 60]}></Lines></div><Row width={40} timed={true}></Row></div>
