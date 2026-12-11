import {createServer} from 'node:http';
import {requireCompletePort} from './port-completion.mjs';

if (process.platform !== 'win32') throw Error('이 웹뷰 비교 페이지는 Windows에서 실행합니다.');
requireCompletePort();
function page(second) {
  const name = second ? 'B' : 'A';
  return `<!doctype html><html lang="ko"><meta charset="utf-8"><title>웹뷰 비교 ${name}</title>
<style>body{font:18px system-ui;margin:0}main{padding:16px;display:grid;gap:12px}button,input{font:inherit}
#target{position:fixed;right:8px;bottom:8px;width:96px;height:40px}output{white-space:pre-wrap}</style>
<main><h1>웹뷰 비교 ${name}</h1><output id="size"></output>
<label>탭 상태 확인용 입력 <input id="entry" autocomplete="off"></label>
<a href="/${second ? 'a' : 'b'}">같은 탭에서 다른 페이지 열기</a>
<a href="/display-capture">상위 문서와 하위 프레임에서 화면 공유 거부 확인</a>
<a href="/failure/http">본문이 있는 HTTP 404 응답 열기</a>
<a href="/failure/empty">문서가 오기 전에 닫힌 연결 열기</a>
<a href="/failure/partial">본문 전송 중 끊긴 문서 열기</a>
<a href="/failure/frame">하위 프레임만 실패하는 문서 열기</a>
<label>주소창에 붙여넣고 실패 후 새로고침할 주소 <input id="retry-url" readonly></label>
<a href="#section" id="section">같은 문서에서 해시 주소로 이동</a>
<a href="/b?case=anchor#section" target="_blank" rel="noopener">새 탭으로 링크 열기</a>
<button id="script-open">스크립트로 새 탭 열기</button><output id="proxy"></output>
<form method="get" action="/b" target="_blank"><input type="hidden" name="case" value="form"><button>새 탭으로 GET 폼 열기</button></form>
<form method="post" action="/posted" target="_blank"><input type="hidden" name="fixture" value="one"><button>새 창으로 POST 폼 보내기</button></form>
<button id="read-count">서버 도달 횟수 보기</button><output id="counts"></output>
<button id="target">좌표 확인</button><output id="hit">클릭 기록 없음</output></main>
<script>
const size=document.getElementById('size'), target=document.getElementById('target');
document.getElementById('retry-url').value=location.origin+'/failure/retry?run='+crypto.randomUUID();
function dimensions(){size.textContent='문서 크기 '+innerWidth+' × '+innerHeight+' CSS px, 배율 '+devicePixelRatio;}
dimensions(); addEventListener('resize',dimensions);
document.getElementById('script-open').onclick=()=>{
  const popup=window.open('/b?case=script#section','_blank');
  const result=document.getElementById('proxy');
  result.textContent=popup===null?'반환값 null':'창 참조 반환';
  if(popup) setTimeout(()=>{result.textContent+=' / 닫힘 '+popup.closed;},1000);
};
document.getElementById('read-count').onclick=async()=>{
  const response=await fetch('/counts'); document.getElementById('counts').textContent=await response.text();
};
target.addEventListener('click',event=>{const r=target.getBoundingClientRect();
document.getElementById('hit').textContent='버튼 안의 클릭 위치 '+(event.clientX-r.left)+', '+(event.clientY-r.top)+' CSS px';});
</script></html>`;
}
// Use the same secure loopback origin and an explicit user gesture in each document.
function displayCapturePage(frame) {
  const title = frame ? '하위 프레임' : '상위 문서';
  return `<!doctype html><html lang="ko"><meta charset="utf-8"><title>화면 공유 거부 확인</title>
<h1>${title}</h1>
<p>버튼을 누르면 선택 창 없이 거부 결과가 표시되어야 합니다. 선택 창이 열리면 취소하고 기록하세요.</p>
<button id="capture">${title} 화면 공유 요청</button> <output role="status" id="result"></output>
${frame ? '' : '<iframe src="/display-capture/frame" title="화면 공유 하위 프레임" allow="display-capture" style="width:95%;height:230px"></iframe>'}
<script>
const result = document.querySelector('#result');
document.querySelector('#capture').onclick = async () => {
  if (!navigator.mediaDevices?.getDisplayMedia) { result.textContent = '화면 공유 API 없음'; return; }
  result.textContent = '응답 대기 중';
  try {
    const stream = await navigator.mediaDevices.getDisplayMedia({video:true});
    for (const track of stream.getTracks()) track.stop();
    result.textContent = '공유 허용됨';
  } catch (error) { result.textContent = '공유 거부됨 (' + error.name + ')'; }
};
</script></html>`;
}
const counts = {anchor:0,script:0,form:0,postedAsGet:0,postedAsPost:0};
const retries=new Set();
function fixtureDocument(title, body) {
  return '<!doctype html><html lang="ko"><meta charset="utf-8"><title>'+title+'</title><h1>'+title+'</h1>'+
    body+'<p><a href="/a">비교 페이지로 돌아가기</a></p></html>';
}
const server = createServer((req,res) => {
  const url = new URL(req.url, 'http://127.0.0.1');
  res.setHeader('Cache-Control','no-store');
  if (req.method === 'GET' && ['/display-capture', '/display-capture/frame'].includes(url.pathname)) {
    res.writeHead(200, {'Content-Type': 'text/html; charset=utf-8'});
    res.end(displayCapturePage(url.pathname.endsWith('/frame')));
    return;
  }
  if(req.method==='GET' && url.pathname.startsWith('/failure/')) {
    const send=(status,title,body)=>{
      res.writeHead(status,{'Content-Type':'text/html; charset=utf-8'});
      res.end(fixtureDocument(title,body));
    };
    switch(url.pathname) {
      case '/failure/http':
        return send(404,'서버가 보낸 404 문서','<p>서버 응답 본문입니다.</p>'+'<!--'+'.'.repeat(700)+'-->');
      case '/failure/empty':
        return req.socket.destroy();
      case '/failure/partial': {
        const html=fixtureDocument('전송 중단','<p>본문 일부가 도착했습니다.</p>'+' '.repeat(4096));
        res.writeHead(200,{'Content-Type':'text/html; charset=utf-8','Content-Length':Buffer.byteLength(html)+512,Connection:'close'});
        res.end(html);
        return;
      }
      case '/failure/frame':
        return send(200,'상위 문서 정상','<iframe title="실패할 하위 문서" src="/failure/empty"></iframe>');
      case '/failure/retry': {
        const run=url.searchParams.get('run');
        if(!run || !/^[a-f0-9-]{36}$/i.test(run)) return send(400,'비교 주소를 다시 복사하세요','');
        if(!retries.has(run)) {
          retries.add(run);
          // A browser may retry an empty HTTP socket on its own. Commit a
          // redirect loop so one navigation deterministically ends in an error.
          res.writeHead(302,{Location:'/failure/loop?run='+run});return res.end();
        }
        return send(200,'재시도 성공','<p>같은 주소의 두 번째 탐색이 완료됐습니다.</p>');
      }
      case '/failure/loop':
        res.writeHead(302,{Location:req.url});return res.end();
    }
  }
  if (req.method === 'GET' && url.pathname === '/counts') {
    res.writeHead(200,{'Content-Type':'application/json'}); res.end(JSON.stringify(counts)); return;
  }
  if (req.method === 'GET' && ['/', '/a', '/b'].includes(url.pathname)) {
    const kind=url.searchParams.get('case');
    if (url.pathname==='/b' && ['anchor','script','form'].includes(kind)) counts[kind]++;
    res.writeHead(200,{'Content-Type':'text/html; charset=utf-8'});
    res.end(page(url.pathname === '/b'));
  } else if (url.pathname === '/posted' && ['GET','POST'].includes(req.method)) {
    counts[req.method === 'GET' ? 'postedAsGet' : 'postedAsPost']++;
    console.log('새 창 폼의 대상에 도달한 메서드',req.method);
    res.writeHead(200,{'Content-Type':'text/plain; charset=utf-8'});
    res.end('폼 요청 수신');
  } else { res.writeHead(404); res.end(); }
});
server.listen(0,'127.0.0.1',() => {
  console.log('각 동작 전후의 횟수를 비교하세요. 링크·스크립트·GET 폼은 누를 때마다 해당 횟수가 1 늘고, POST 폼은 두 posted 횟수가 그대로여야 합니다.');
  console.log('양쪽 앱의 인앱 탭에서 같은 주소를 여세요. http://127.0.0.1:'+server.address().port+'/a');
});
