const {JSDOM}=require(process.argv[2]+'/node_modules/jsdom');
const d=new JSDOM('<div></div>'); const el=d.window.document.querySelector('div');
el.style.clipPath="path('M0 0h400v600h-400Z')"; console.log(el.style.clipPath);
