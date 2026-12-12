const {JSDOM}=require(process.argv[2]+'/node_modules/jsdom');
const d=new JSDOM('<style>.a{max-height:720px}.a{max-height:calc(100dvh - 48px)}</style><div class=a></div>');
console.log(d.window.getComputedStyle(d.window.document.querySelector('.a')).maxHeight);
