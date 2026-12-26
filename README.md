# PengVIn 简体中文指南与成就汉化补丁

**只想把启动器和游戏内菜单切换成中文？** PengVIn 0.3.3 的新版预览构建已内置简体中文，先试第一步。只有成就名称和说明仍显示英文时，才需要安装本仓库的社区补丁。

## 一、开启内置简体中文

1. 打开启动器，进入 **Settings（设置）**，找到 **Language（语言）**，选择 **简体中文**。
2. 完全退出正在运行的游戏，从启动器重新启动。打开 PengVIn 菜单，检查“常规、显示、画质、输入、叠加层、存档、模组”等标签。
3. 如果语言列表里没有中文，先更新到带有简体中文的构建。旧版菜单补丁请勿叠加安装。

[查看启动器、安装程序与游戏内菜单的中文补丁记录](https://radicle.network/nodes/oak.radicle.garden/rad%3Az2K8fticzSEZb5PF9YDFk2GHY3V3b/patches/b1319f6fc0577e276f4e7146d92939a5020ca955)

## 二、补齐成就中文

补丁覆盖 **55 项成就**，包括白金成就、名称、解锁条件和游戏内弹窗。隐藏成就保留原有揭示逻辑。部分任务名为社区自译。

| 界面 | 英文示例 | 中文显示 |
| --- | --- | --- |
| 成就名称 | Just Like Paradise | 如临天堂 |
| 解锁条件 | Complete Gone Fishing. | 完成任务“钓鱼去”。 |
| 白金标记 | Platinum | 白金 |

只在简体中文模式下替换匹配的文本。未匹配的条目保留原文。补丁不改存档、解锁状态、分数或 OpenXBL 原始数据，也不提供成就图标。已下载的图标可以继续使用，无需重新填写密钥。

### 安装前检查

适用于 Linux 上使用源码更新的 PengVIn。已在 CachyOS 的 0.3.3 预览构建 `2a07e65b` 检查源码匹配。需要能够正常编译上游项目的 Rust 环境，以及 Bash、Git、flock、Python 3、Pillow、Fontconfig 和 Noto Sans CJK SC。请先退出游戏和启动器。

在 CachyOS 或 Arch Linux 上可用以下命令补充字体和图像处理依赖。

```bash
sudo pacman -S --needed python-pillow fontconfig noto-fonts-cjk
```

### 安装并立即生效

```bash
git clone https://github.com/alexing0805/PengVIn-zh.git
cd PengVIn-zh
bash patch.sh install
bash patch.sh build
```

安装和编译使用普通用户权限。安装步骤会检查当前源码，并在 PengVIn 的更新目录中添加 Cargo 编译包装脚本。编译步骤会在临时源码副本中加入译文，用本机字体补齐弹窗字形。检查通过后才替换当前程序，旧程序会备份到 `staging/pengvin-before-zh-build.*`。

如果只执行了 `install`，现有程序不会立刻变化。下次启动器从源码更新时，包装脚本会尝试自动加入汉化。直接安装预编译程序或清空更新目录可能会绕过这一步。

## 三、验证与排错

重新打开启动器，选择简体中文，查看“成就”中的已解锁条目。若仍是英文，请查看编译日志。

```bash
tail -n 20 "${XDG_DATA_HOME:-$HOME/.local/share}/PengVIn/staging/.cargo/menu-zh.log"
```

- **看到 `pengvin-canvas localized`、`pengvin-vk localized` 和 `pengvin localized`** 表示字库、弹窗和启动器均已编译。
- **提示已有 `staging/.cargo`** 时脚本会停止。先确认是否安装了其他补丁，不要直接删除已有配置。
- **出现 `using upstream` 或 `original fallback`** 说明某一部分没有应用成功。上游改动可能需要重新适配。反馈时请附上版本号和相关日志，隐去个人路径与密钥。
- **列表正常、弹窗缺字** 时，运行 `fc-match "Noto Sans CJK SC"` 检查字体，安装后重新编译。

## 四、更新补丁或卸载

在本仓库目录内操作。更新本补丁时先停用旧版，再拉取新文件并重新安装。

```bash
bash patch.sh remove
git pull --ff-only
bash patch.sh install
bash patch.sh build
```

如需卸载，只运行以下两条命令。第一条把本补丁的配置移至 `staging/zh-disabled-*`，第二条重新编译当前版本。上游自带的中文菜单仍然可用。

```bash
bash patch.sh remove
bash patch.sh build
```

本仓库仅提供社区翻译及编译辅助脚本，不包含游戏文件、启动器二进制文件、字体文件或个人数据。
