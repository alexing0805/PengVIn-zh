#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
p="${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn"
stage=$p/staging
z=$stage/.cargo
src=$(readlink -e "$p/current/source") || { echo '未找到 PengVIn 源码安装目录'; exit 1; }
mkdir -p "$stage"
exec 9<>"$p/update.lock"
flock -n 9 || { echo '更新进行中，请稍后重试'; exit 1; }
case ${1:-help} in
 install)
  [[ ! -e $z && ! -L $z ]] || { echo '已有 staging/.cargo，已停止以免覆盖'; exit 1; }
  tmp=$(mktemp -d "$stage/.zh.XXXXXXXX")
  trap 'rm -rf -- "$tmp"' EXIT
  install -m755 pengvin-language "$tmp/"
  install -m644 menu.py achievement_zh.rs "$tmp/"
  printf '[build]\nrustc-workspace-wrapper = ".cargo/pengvin-language"\n' > "$tmp/config.toml"
  /usr/bin/python3 -I "$tmp/menu.py" --check
  touch "$tmp/.pengvin-zh-installed"
  mv -T "$tmp" "$z"
  trap - EXIT
  echo '已启用更新时汉化。现在生效请执行 bash patch.sh build'
  ;;
 remove)
  test -f "$z/.pengvin-zh-installed" || { echo '未找到本补丁标记'; exit 1; }
  mv -T "$z" "$stage/zh-disabled-$(date +%s)-$$"
  echo '已停用。执行 bash patch.sh build 还原程序'
  ;;
 build)
  [[ ! -e "$stage/source" && ! -L "$stage/source" ]] || { echo '更新工作目录被占用'; exit 1; }
  mkdir "$stage/source"
  trap 'rm -rf -- "$stage/source"' EXIT
  git clone --local --quiet "$src" "$stage/source"
  cd "$stage/source"
  test "$(git rev-parse HEAD)" = "$(git -C "$src" rev-parse HEAD)"
  export CARGO_TARGET_DIR="$stage/target"
  if [[ -f $z/.pengvin-zh-installed ]]; then
   /usr/bin/python3 -I "$z/menu.py" --check
   : > "$z/menu-zh.log"
   touch apps/pengvin/src/main.rs crates/{pengvin-canvas,pengvin-vk}/src/lib.rs
  elif [[ -e $z ]]; then echo '检测到其他 Cargo 配置，停止'; exit 1; fi
  cargo build --release --locked -p pengvin --no-default-features --features launcher
  if [[ -f $z/.pengvin-zh-installed ]]; then
   for name in pengvin-canvas pengvin-vk pengvin; do
    grep -q " $name localized$" "$z/menu-zh.log" || { echo '汉化未完整应用，保留原程序'; exit 1; }
   done
  fi
  exe=$(dirname "$src")/pengvin
  test "$(readlink -e "$p/current/source")" = "$src"
  cp -p "$exe" "$stage/pengvin-before-zh-build.$$"
  out=$(mktemp "$exe.zh.XXXXXXXX")
  install -m755 "$CARGO_TARGET_DIR/release/pengvin" "$out"
  "$out" --version
  mv -T "$out" "$exe"
  echo '编译完成，请重新打开启动器'
  ;;
 *) echo '用法：bash patch.sh install | build | remove'; exit 1;;
esac
