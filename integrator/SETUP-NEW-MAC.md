# 새 Mac에서 이식 작업 이어 가기 — 처음부터 (2026-12-13)

빈 Mac(git도 없는 상태)에서 DSH 이식 작업을 이어 가기 위한 순서다. 위에서부터 차례대로 하면 된다.
명령은 모두 "터미널" 앱에 붙여 넣는다. 이 파일은 GitHub 웹에서도 읽을 수 있다:
`https://github.com/Malko-opensource/dsh-rust-port/blob/checks/integrator/SETUP-NEW-MAC.md` (로그인 필요, 비공개 저장소).

옛 Mac의 버전 기준: Node 26.13.1, npm 11.20.0, Rust/cargo 1.99.1(2026-12-14부터 1.100.1, 1-4 참고), pnpm 11.28.5(원본용), sccache 0.21.0, gh CLI, Grok CLI 2.0.15.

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

### 1-4. Rust (1.100.1로 맞춘다)
이식 전체가 Rust 1.100.1을 쓴다(E-202, 2026-12-14). GPUI 0.3.0(gpui-macros)이 1.100 이상을 요구한다.
제품 저장소 맨 위의 `rust-toolchain.toml`이 1.100.1과 아래 대상(target)을 고정하므로, 그 안에서는
`cargo`가 저절로 1.100.1을 쓴다. 대상과 구성요소는 여기서 미리 받아 둔다(나중 빌드는 `--offline`).
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
rustup toolchain install 1.100.1 --component clippy --component rustfmt
rustup default 1.100.1
rustup target add --toolchain 1.100.1 x86_64-pc-windows-msvc     # Windows(PC #3) 타입 검사용
rustup target add --toolchain 1.100.1 x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu   # Linux 타입 검사용
cargo --version    # cargo 1.100.1
```
- 예전 1.99.1은 지워도 된다. 남겨 두면 `RUSTUP_TOOLCHAIN=1.99.1`로 비교할 수 있다(`cargo +1.99.1`은
  `cargo-q.sh`를 거치면 쓸 수 없다: 앞에 `--config`가 붙는다).
- Windows/Linux 대상 검사(`cargo check --target ...`)는 C 컴파일러가 필요한 crate(rusqlite 등) 앞에서 멈춘다.
  무엇이 되고 무엇이 막히는지는 `integrator/handoff/gpui.md`의 2026-12-14 desktop-core 절에 있다.
- macOS의 Metal 셰이더 컴파일러(Xcode의 Metal Toolchain)는 받지 않는다. GPUI는 `runtime_shaders` 기능으로 빌드한다.

### 1-5. pnpm (원본 설치용)
Node 25부터 corepack이 Node에 들어 있지 않다. `corepack: command not found`가 나오면 먼저 `brew install corepack`.
```bash
corepack enable
corepack prepare pnpm@11.28.5 --activate
pnpm --version     # 11.28.5
```

---

## 2. 작업 폴더 정하기

세 저장소를 한 폴더 아래 나란히 받는다. 폴더 위치는 자유다(2026-12-13에 절대 경로를 없앴다. 각 스크립트와 설정은 자기 위치에서 옆 저장소를 찾는다). 아래는 `~/factory`를 쓴다고 보고 적었다.
```bash
mkdir -p ~/factory ~/dsh-build/sccache
```

---

## 3. 저장소 받기

GitHub 로그인(브라우저가 열린다):
```bash
gh auth login        # GitHub.com → HTTPS → Login with a web browser
gh auth setup-git
```
```bash
cd ~/factory
git clone -b port/2026-12-12 https://github.com/Malko-opensource/dsh-rust-port.git dsh-rust-port
git clone -b checks          https://github.com/Malko-opensource/dsh-rust-port.git dsh-rust-port-checks
git clone https://github.com/Malko-opensource/software-factory.git software-factory
```
폴더 이름 세 개(`dsh-rust-port`, `dsh-rust-port-checks`, `software-factory`)는 바꾸지 않는다. `imfacto-atlas-harness`(DSH 포크)는 사내망 때문에 옛 Mac에 남는다.

---

## 4. 고정 원본 받기 (`original-841f76d`)
```bash
cd ~/factory/dsh-rust-port-checks
git clone https://github.com/deepseek-ai/deepseek-harness.git original-841f76d
cd original-841f76d && git checkout 841f76d3c519 && rm -rf .git && pnpm install
cp -Rp ~/factory/dsh-rust-port-checks/integrator/original-overlay/. ~/factory/dsh-rust-port-checks/original-841f76d/
```

---

## 5. 제품 의존성과 오프라인 crate
```bash
cd ~/factory/dsh-rust-port && npm ci && node tools/original-replay.mjs prepare
cargo fetch --manifest-path runtime/Cargo.toml && cargo fetch --manifest-path desktop/Cargo.toml
cd ~/factory/dsh-rust-port-checks && for t in */runtime/Cargo.toml */Cargo.toml */desktop/Cargo.toml; do [ -f "$t" ] && cargo fetch --manifest-path "$t"; done
```

---

## 6. 빌드 대기열 설정

런타임 크레이트 컴파일 하나가 메모리를 약 7GB 쓴다. 동시 빌드 수 = 메모리GB ÷ 14 정도(최소 1). 예: 64GB면 4.
```bash
sed -i '' 's/^SLOTS=${CARGO_Q_SLOTS:-2}/SLOTS=${CARGO_Q_SLOTS:-4}/' ~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
```
빌드 결과(`target/`)는 각 폴더 안에 새로 생긴다. sccache 캐시는 `~/dsh-build/sccache`를 쓴다.

---

## 7. 상태 확인 — 여기까지 되면 이전 끝

```bash
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
cd ~/factory/dsh-rust-port
$Q check --offline --manifest-path runtime/Cargo.toml --lib --tests     # 처음엔 20분쯤 걸린다
npm run build:ui                                                         # app/dist는 저장소에 없다. 없으면 데스크톱 검사가 frontendDist 오류로 멈춘다
(cd desktop && $Q check --offline --tests)
node --test tools/port.test.mjs                                          # 옛 Mac: 571 통과, 0 실패
node tools/thread-policy.mjs                                             # 기준선 214, 넘으면 안 된다
$Q test --offline --manifest-path runtime/Cargo.toml --lib -- experimental::liveshare experimental::timeline   # 187 통과
```

SDK 재생 시험(옛 Mac: 48개 중 5개 통과가 기준):
```bash
cd ~/factory/dsh-rust-port
$Q build --offline --manifest-path runtime/Cargo.toml --bin dsh
node tools/original-replay.mjs run --port runtime/target/debug/dsh --name newmac-first snapshots/sdk
```
결과는 `inventory/replay/newmac-first.json`. 통과 5개(retained V3 max-tokens, bash-tool, max-tokens-continue, multi-turn, text-turn)가 같으면 정상이다.

---

## 8. Claude Code와 리뷰 도구

- Claude 데스크톱 앱을 설치하고 로그인한 뒤, Code 탭에서 작업 폴더 `~/factory/software-factory`로 세션을 연다(통합 담당 세션이 쓰던 폴더).
- 옛 Mac의 메모리 파일(`~/.claude/projects/-Volumes-Backup-software-factory/memory/`)을 새 Mac의 `~/.claude/projects/<새 폴더 경로의 / 를 - 로 바꾼 이름>/memory/`(예: `-Users-<이름>-factory-software-factory`)로 복사하면 이전 세션이 배운 규칙(한국어 답변, 빌드 결과 정리, 백업 규칙 등)을 그대로 쓴다.
- Grok 리뷰: Grok CLI를 설치하고 로그인한 뒤, Claude Code에 `grok-build` 플러그인(https://github.com/xai-org/grok-build-plugin-cc)을 설치한다. 리뷰는 `integrator/grok-review.sh <이름>`이 `integrator/reviews/<이름>.prompt`를 읽어 돌린다.

---

## 9. 다음 작업 (순서)

1. `integrator/integration-todo.md` 맨 아래 "WRAP-UP" 절과 그 위 기록을 읽는다.
2. 남은 작업자 일: 셸 상주 도구 2개 시험(`handoff/shell.md`), 플러그인 관리자 결함 주입 검사(`handoff/plugin-manager.md`), 세션 호스트 고칠 거리 3개(`handoff/session-host.md`), 척추 요청 10·19·36·56·57·E와 run_teardown 순서 변경(`briefs/spine-asks.md`), 라이브 공유 다음 단계(`briefs/expA-remaining.md`), 터미널 `start_send` 버그 수정.
3. 핵심 통합 배치: 플러그인 등록(`runtime/src/plugins/mod.rs`), Cargo 추가(html5ever, encoding_rs, tokio `net`·`signal`, windows-sys `Win32_System_Console` 등), 실행 파일 분기 — 줄 단위 목록은 integration-todo.md에 영역별로 있다.
4. 데스크톱을 공용 기반(plugin_host 루트) 위로 옮긴다.
5. 담당자 없는 원본 패키지(`coverage-audit/summary.md`) 중 우선순위 높은 것부터 작업자를 붙인다.
6. 사이클이 끝날 때마다 `integrator/backup-push.sh "요약"`으로 올린다.
