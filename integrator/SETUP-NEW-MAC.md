# 새 Mac에서 이식 작업 이어 가기 — 처음부터 (2026-12-13)

빈 Mac(git도 없는 상태)에서 DSH 이식 작업을 이어 가기 위한 순서다. 위에서부터 차례대로 하면 된다.
명령은 모두 "터미널" 앱에 붙여 넣는다. 이 파일은 GitHub 웹에서도 읽을 수 있다:
`https://github.com/Malko-opensource/dsh-rust-port/blob/checks/integrator/SETUP-NEW-MAC.md` (로그인 필요, 비공개 저장소).

옛 Mac의 버전 기준: Node 26.13.1, npm 11.20.0, Rust/cargo 1.99.1, pnpm 11.28.5(원본용), sccache 0.21.0, gh CLI, Grok CLI 2.0.15.

---

## 1. 기본 도구 (약 20~30분)

### 1-1. 개발자 도구 (git이 여기 들어 있다)
```bash
xcode-select --install
```
창이 뜨면 "설치"를 누른다. 끝나면 확인:
```bash
git --version
```

### 1-2. Homebrew
```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
```
설치가 끝나면 화면 마지막에 나오는 "Next steps"의 두 줄(`echo ... >> ~/.zprofile`, `eval ...`)을 그대로 실행한다. 확인:
```bash
brew --version
```

### 1-3. Node, GitHub CLI, sccache
```bash
brew install node gh sccache
node --version     # v26.x 이면 된다 (원본 요구: ^24.22.3 또는 >=26.13.1)
```

### 1-4. Rust (1.99.1로 맞춘다)
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
rustup toolchain install 1.99.1
rustup default 1.99.1
rustup target add x86_64-pc-windows-msvc      # Windows 코드 타입 검사용
cargo --version    # cargo 1.99.1
```

### 1-5. pnpm (원본 설치용)
```bash
corepack enable
corepack prepare pnpm@11.28.5 --activate
pnpm --version     # 11.28.5
```

---

## 2. 작업 폴더 만들기 — `/Volumes/Backup`을 그대로 쓴다

스크립트, 설정, 지시문 곳곳에 `/Volumes/Backup/...` 경로가 박혀 있다. 새 Mac 내장 디스크에 이름이 `Backup`인 APFS 볼륨을 하나 더 만들면 경로를 하나도 안 고치고 쓸 수 있다. (외장 USB 디스크는 다시 쓰지 않는다 — 2026-12-12에 빠져서 작업이 멈췄다.)

```bash
diskutil list internal | grep "APFS Container"     # 예: "Apple_APFS Container disk3"
sudo diskutil apfs addVolume disk3 APFS Backup     # disk3 자리에 위에서 본 컨테이너 이름
ls /Volumes/Backup                                 # 빈 폴더가 보이면 성공
```
디스크 유틸리티 앱에서 "+ 볼륨 추가"로 이름을 `Backup`으로 만들어도 같다.

빌드 캐시 폴더(옛 Mac 사용자 이름 기준 경로):
```bash
mkdir -p ~/dsh-build/sccache
```
새 Mac의 사용자 이름이 `potatoclone`이 아니면 `integrator/cargo-q.sh`와 `integrator/ssd-sweep.sh` 안의 `/Users/potatoclone/dsh-build`를 `$HOME/dsh-build`로 바꾼다(3단계 뒤에). 다른 곳에서는 이 경로를 쓰지 않는다.

---

## 3. 저장소 받기

GitHub 로그인(브라우저가 열린다):
```bash
gh auth login        # GitHub.com → HTTPS → Login with a web browser
gh auth setup-git
```

이식 저장소를 두 번 받는다. 하나는 제품, 하나는 작업자 검사 폴더다(같은 저장소의 다른 가지).
```bash
cd /Volumes/Backup
git clone -b port/2026-12-12 https://github.com/Malko-opensource/dsh-rust-port.git dsh-rust-port
git clone -b checks          https://github.com/Malko-opensource/dsh-rust-port.git dsh-rust-port-checks
```
조사 쪽(위키, 장부). 이식 작업자에게는 주지 않는 자료다:
```bash
git clone https://github.com/Malko-opensource/software-factory.git software-factory
```
`imfacto-atlas-harness`(DSH 포크)는 사내망 때문에 옛 Mac에 남는다. 받지 않는다.

---

## 4. 고정 원본 받기 (`original-841f76d`)

원본은 저장소에 넣지 않았다(공개 MIT 저장소에서 다시 받는다).
```bash
cd /Volumes/Backup/dsh-rust-port-checks
git clone https://github.com/deepseek-ai/deepseek-harness.git original-841f76d
cd original-841f76d
git checkout 841f76d3c519
rm -rf .git            # 검사 폴더 저장소 안에 중첩 저장소가 생기지 않게 (원본은 읽기 전용 기준본)
pnpm install           # 원본의 patches/와 node-pty 등 네이티브 모듈까지 설치
```

작업자들이 원본 안에 만들어 둔 기록용 스크립트를 되돌려 놓는다:
```bash
cd /Volumes/Backup/dsh-rust-port-checks
cp -Rp integrator/original-overlay/. original-841f76d/
```

SDK 재생 시험용 실행 스위치를 원본에 넣는다:
```bash
cd /Volumes/Backup/dsh-rust-port
node tools/original-replay.mjs prepare
```

---

## 5. 제품 의존성과 오프라인 crate

```bash
cd /Volumes/Backup/dsh-rust-port
npm ci
```

빌드는 모두 `--offline`으로 돈다. 처음 한 번은 인터넷으로 crate를 받아 둔다:
```bash
cd /Volumes/Backup/dsh-rust-port
cargo fetch --manifest-path runtime/Cargo.toml
cargo fetch --manifest-path desktop/Cargo.toml
cd /Volumes/Backup/dsh-rust-port-checks
for t in */runtime/Cargo.toml */Cargo.toml */desktop/Cargo.toml; do [ -f "$t" ] && cargo fetch --manifest-path "$t"; done
```

---

## 6. 빌드 대기열 설정

옛 Mac은 메모리 16GB라 동시 빌드를 2개로 줄였다. 런타임 크레이트 컴파일 하나가 메모리를 약 7GB 쓴다. 새 Mac 메모리에 맞게 정한다(대략 메모리GB ÷ 14, 최소 1).
```bash
# 예: 64GB면 4
sed -i '' 's/^SLOTS=${CARGO_Q_SLOTS:-2}/SLOTS=${CARGO_Q_SLOTS:-4}/' /Volumes/Backup/dsh-rust-port-checks/integrator/cargo-q.sh
```
빌드 결과(`target/`)는 각 폴더 안에 새로 생긴다. 옛 Mac처럼 `~/dsh-build`로 옮길 필요는 없다(이제 `/Volumes/Backup` 자체가 내장 디스크다).

---

## 7. 상태 확인 — 여기까지 되면 이전 끝

```bash
Q=/Volumes/Backup/dsh-rust-port-checks/integrator/cargo-q.sh
cd /Volumes/Backup/dsh-rust-port
$Q check --offline --manifest-path runtime/Cargo.toml --lib --tests     # 처음엔 20분쯤 걸린다
(cd desktop && $Q check --offline --tests)
node --test tools/port.test.mjs                                          # 옛 Mac: 571 통과, 0 실패
node tools/thread-policy.mjs                                             # 기준선 214, 넘으면 안 된다
$Q test --offline --manifest-path runtime/Cargo.toml --lib -- experimental::liveshare experimental::timeline   # 187 통과
```

SDK 재생 시험(옛 Mac: 48개 중 5개 통과가 기준):
```bash
cd /Volumes/Backup/dsh-rust-port
$Q build --offline --manifest-path runtime/Cargo.toml --bin dsh
node tools/original-replay.mjs run --port runtime/target/debug/dsh --name newmac-first snapshots/sdk
```
결과는 `inventory/replay/newmac-first.json`. 통과 5개(retained V3 max-tokens, bash-tool, max-tokens-continue, multi-turn, text-turn)가 같으면 정상이다.

---

## 8. Claude Code와 리뷰 도구

- Claude 데스크톱 앱을 설치하고 로그인한 뒤, Code 탭에서 작업 폴더 `/Volumes/Backup/software-factory`로 세션을 연다(통합 담당 세션이 쓰던 폴더).
- 옛 Mac의 메모리 파일(`~/.claude/projects/-Volumes-Backup-software-factory/memory/`)을 같은 경로로 복사하면 이전 세션이 배운 규칙(한국어 답변, 빌드 결과 정리, 백업 규칙 등)을 그대로 쓴다.
- Grok 리뷰: Grok CLI를 설치하고 로그인한 뒤, Claude Code에 `grok-build` 플러그인(https://github.com/xai-org/grok-build-plugin-cc)을 설치한다. 리뷰는 `integrator/grok-review.sh <이름>`이 `integrator/reviews/<이름>.prompt`를 읽어 돌린다.

---

## 9. 다음 작업 (순서)

1. `integrator/integration-todo.md` 맨 아래 "WRAP-UP" 절과 그 위 기록을 읽는다.
2. 남은 작업자 일: 셸 상주 도구 2개 시험(`handoff/shell.md`), 플러그인 관리자 결함 주입 검사(`handoff/plugin-manager.md`), 세션 호스트 고칠 거리 3개(`handoff/session-host.md`), 척추 요청 10·19·36·56·57·E와 run_teardown 순서 변경(`briefs/spine-asks.md`), 라이브 공유 다음 단계(`briefs/expA-remaining.md`), 터미널 `start_send` 버그 수정.
3. 핵심 통합 배치: 플러그인 등록(`runtime/src/plugins/mod.rs`), Cargo 추가(html5ever, encoding_rs, tokio `net`·`signal`, windows-sys `Win32_System_Console` 등), 실행 파일 분기 — 줄 단위 목록은 integration-todo.md에 영역별로 있다.
4. 데스크톱을 공용 기반(plugin_host 루트) 위로 옮긴다.
5. 담당자 없는 원본 패키지(`coverage-audit/summary.md`) 중 우선순위 높은 것부터 작업자를 붙인다.
6. 사이클이 끝날 때마다 `integrator/backup-push.sh "요약"`으로 올린다.
