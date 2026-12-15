export function outputBlocks(blocks,loadImage){
const rows=[];
for(let i=0;i<blocks.length;i++){
const block=blocks[i];
if(block.type!=="image"){rows.push({key:i,block});continue;}
const start = i;
const group = [block];
while (i + 1 < blocks.length) {
                    const next = blocks[i + 1];
                    if (next === undefined || next.type !== 'image')
                        break;
                    group.push(next);
                    i += 1;
                }
rows.push({key:start,images:{
                        images: group.map(({ attachment }) => ({ attachment })), loadImage, align: 'start',
                    }});
}
return rows;
}
