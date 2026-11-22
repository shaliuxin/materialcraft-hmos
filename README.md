# MaterialCraft HarmonyOS 移植项目

将 [MaterialCraft](https://github.com/storytold/materialcraft) v0.4.1 移植到鸿蒙系统。

## 项目信息

- **bundleName**: `cn.shaliuxin.materialcraft`
- **应用名**: MaterialCraft
- **版本**: 0.4.1 (versionCode: 401)
- **上游**: https://github.com/storytold/materialcraft

## 技术栈

- Rust 内核 + egui-wgpu 直接绘制
- ArkTS (UIAbility + XComponent) 外壳
- C++ N-API 桥 (bridge.cpp)
- wgpu GLES 后端

## 目录结构

```
materialcraft-hmos/
├── AppScope/                  # 应用级配置
│   ├── app.json5              # bundleName, 版本
│   └── resources/base/        # 应用图标、名称
├── entry/                     # 主模块
│   ├── build-profile.json5    # ABI 配置
│   ├── src/main/
│   │   ├── cpp/               # C++ N-API 桥
│   │   │   ├── bridge.cpp     # NAPI 桥接
│   │   │   ├── CMakeLists.txt # 原生构建
│   │   │   └── types/         # TypeScript 类型声明
│   │   ├── ets/               # ArkTS UI 层
│   │   │   ├── entryability/  # 应用入口
│   │   │   └── pages/         # 页面
│   │   ├── module.json5       # 模块配置
│   │   └── resources/         # 资源文件
│   └── ohosTest/              # 测试
├── native/rust/               # Rust 适配层
│   ├── Cargo.toml             # 依赖配置
│   └── src/                   # FFI 桥接代码
├── third_party/               # 第三方依赖
│   └── wgpu-hal-30.0.1/       # vendored wgpu-hal GLES 修补
├── scripts/                   # 构建脚本
│   ├── build_native.sh        # Rust 交叉编译
│   ├── dev.sh                 # 一键构建+安装+启动
│   └── verify_native.py       # HAP 验证
└── hvigor/                    # 构建工具配置
```

## 编译验证

```bash
cd native/rust && cargo check  # ✅ 通过，0 错误
```

## 移植状态

| 项目 | 状态 |
|------|------|
| 项目骨架 | ✅ 完成 |
| 配置文件 | ✅ 完成 |
| ArkTS UI 层 | ✅ 完成 |
| C++ N-API 桥 | ✅ 完成 |
| Rust 适配层 | ✅ 完成 |
| winit OHOS stub | ✅ 完成（`third_party/winit-ohos-stub`） |
| 构建脚本 | ✅ 完成 |
| egui-wgpu 渲染集成 | ✅ 完成（占位 UI 可渲染） |
| 触控/手写笔输入 | ✅ 基础输入映射完成 |
| 双 ABI 交叉编译 | ✅ 完成（arm64-v8a + x86_64 release） |
| HAP 打包（unsigned） | ✅ 完成（`entry-default-unsigned.hap`，20MB） |
| HAP 校验 | ✅ 完成（ELF 183/62 + bundleName 通过） |
| 真实 MaterialCraftApp UI | 🚧 待接入（当前为占位 UI） |
| 文件导入/导出 | 🚧 待完成 |
| 系统字体注入 | 🚧 待完成 |
| 签名（.p7b） | ⏳ 待配置（需 DevEco 登录华为开发者账号自动签名） |

## 构建

### 前置条件

1. DevEco Studio (含 SDK 26.0.0+)
2. Rust 1.95+ (含 ohos targets)
3. `rustup target add aarch64-unknown-linux-ohos x86_64-unknown-linux-ohos`

### 一键构建

```bash
scripts/dev.sh build   # 构建 HAP
scripts/dev.sh run     # 构建 + 安装 + 启动
scripts/dev.sh launch  # 仅启动
```

### 手动步骤

```bash
# 1. 编译 Rust 原生库
scripts/build_native.sh

# 2. 编译 HAP
ohpm install
hvigorw assembleHap --mode module -p product=default -p buildMode=debug

# 3. 验证
scripts/verify_native.py entry/build/default/outputs/default/entry-default-unsigned.hap
```

## 移植状态

| 项目 | 状态 |
|------|------|
| 项目骨架 | ✅ 完成 |
| 配置文件 | ✅ 完成 |
| ArkTS UI 层 | ✅ 完成 |
| C++ N-API 桥 | ✅ 完成 |
| Rust 适配层 | ✅ 完成 |
| winit OHOS stub | ✅ 完成（`third_party/winit-ohos-stub`） |
| 构建脚本 | ✅ 完成 |
| egui-wgpu 渲染集成 | ✅ 完成（占位 UI 可渲染） |
| 触控/手写笔输入 | ✅ 基础输入映射完成 |
| 双 ABI 交叉编译 | ✅ 完成（arm64-v8a + x86_64 release） |
| HAP 打包（unsigned） | ✅ 完成（`entry-default-unsigned.hap`，20MB） |
| HAP 校验 | ✅ 完成（ELF 183/62 + bundleName 通过） |
| 真实 MaterialCraftApp UI | 🚧 待接入（当前为占位 UI） |
| 文件导入/导出 | 🚧 待完成 |
| 签名（.p7b） | ⏳ 待配置（需 DevEco 登录华为开发者账号自动签名） |

## 参考

- 移植检查清单: `C:\Users\mingh\OneDrive\Documents\craft-鸿蒙移植通用检查清单.md`
| 参考项目: `/c/Users/mingh/pcwork/hmos/` (PhotoCraft 移植)
