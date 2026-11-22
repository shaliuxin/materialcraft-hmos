# MaterialCraft 鸿蒙移植经验总结

## 项目信息

- **源项目**: https://github.com/storytold/materialcraft v0.4.1
- **目标平台**: HarmonyOS (phone / tablet / 2in1)
- **移植日期**: 2026-11-21
- **参考项目**: PhotoCraft 鸿蒙移植 (/c/Users/mingh/pcwork/hmos/)

## 技术栈对比

| 层级 | PhotoCraft | MaterialCraft |
|------|-----------|---------------|
| Rust 内核 | photocraft-ui-egui | materialcraft-ui-egui |
| 渲染后端 | wgpu GLES | wgpu GLES (同版本 30.0.1) |
| egui 版本 | 0.37.0 (storytold fork) | 0.37.0 (storytold fork) |
| 窗口系统 | winit | winit |

两者完全同栈，可直接复用移植架构。

## 关键配置

- **bundleName**: `cn.shaliuxin.materialcraft` (遵循包名铁律)
- **应用名**: MaterialCraft (无后缀)
- **versionName**: 0.4.1 (跟随上游)
- **versionCode**: 401 (major×100 + minor×10 + patch)

## 已完成工作

1. 项目骨架搭建 (AppScope / entry / hvigor / native/rust)
2. 所有配置文件 (app.json5 / build-profile.json5 / oh-package.json5 / module.json5)
3. ArkTS 基础层 (EntryAbility / Index)
4. C++ N-API 桥 (bridge.cpp / CMakeLists.txt)
5. Rust 适配层 (lib.rs / bridge.rs / render.rs / input.rs / startup.rs)
6. 构建脚本 (build_native.sh / dev.sh / verify_native.py)
7. 第三方依赖 (wgpu-hal-30.0.1 带 GLES uniform-block 修补)
8. **winit OHOS stub** (`third_party/winit-ohos-stub`) — 解决 eframe/egui-winit 在 OHOS 上
   的编译阻塞，详见下节
9. **双 ABI release 交叉编译** — arm64-v8a + x86_64 均产出 `libmaterialcraft_hmos.a`
10. **HAP 打包** — `entry-default-unsigned.hap` (20MB)，含两个 ABI 的 `libmaterialcraft.so`
11. **HAP 校验** — `verify_native.py` 全通过 (ELF machine 183/62 + bundleName)

## winit OHOS stub 决策（核心难点）

### 问题

`eframe` / `egui-winit` / `egui-winit` 在 OHOS target 上编译失败：

- winit fork (rev `a517b384`) 无 OHOS 平台实现
- `winit/build.rs` 的 `free_unix = all(unix, not(apple), not(android), not(emscripten))`
  为真，但 `x11_platform` / `wayland_platform` 都需对应 feature 才开启
- OHOS 落入"unix 但无窗口后端"的死角 → `platform_impl/mod.rs` 触发
  `compile_error!("The platform you're compiling for is not supported by winit")`

### 依赖图

`Cargo.lock` 中只有 3 个 crate 依赖 `winit`：`eframe`、`egui-wgpu`、`egui-winit`。
`egui-winit` 把 `winit` 声明为**非可选**依赖，所以 feature 开关无效——
`default-features = false` 也救不了，因为 `winit = { workspace = true }`
会继承上游 workspace 的 feature 集，而 OHOS 下那些 feature 对应的后端全编不过。

### 选型对比

| 方案 | 结果 |
|------|------|
| 给 winit 开 `x11` feature | ❌ 编译真实 X11 后端 (x11-dl/x11rb/calloop)，运行时 dlopen libX11 必然失败 |
| 排除所有依赖 eframe 的 crate (anicraft 方案) | ❌ MaterialCraft 的 UI 就是产品 (`ui-egui` 8996 行)，不能排除 |
| **stub crate 镜像 winit API 表面** | ✅ **选中** |

### stub 方案

`third_party/winit-ohos-stub` 是一个完整镜像 winit 0.30.13 API 表面的 stub crate：

- cargo 解析、下游 crate 类型检查全部通过
- 不链接任何窗口代码——渲染路径 (`render.rs`) 直接用 `egui_wgpu::Renderer`
  + `ctx.run_ui`，完全不碰 winit
- `[patch.crates-io] winit = { path = "../../third_party/winit-ohos-stub" }`
  替换上游 git patch

### 踩坑记录

1. **`EventLoop::with_user_event()` 返回类型**：真实 winit 返回 `EventLoopBuilder<T>`，
   不是 `EventLoop<T>`。eframe 的 `let mut builder = EventLoop::with_user_event();
   hook(&mut builder); Ok(builder.build()?)` 依赖这个精确形状。
2. **`T: 'static` bound**：`EventLoop<T>` / `EventLoopBuilder<T>` / `EventLoopProxy<T>` /
   `EventLoopWindowTarget<T>` 都需要 `T: 'static`，与真实 winit 一致。
3. **`build(&mut self)` 不是 `build(self)`**：eframe 持有 `&mut builder` 调 build。
4. **`ControlFlow::WaitUntil(Instant)` / `StartCause::ResumeTimeReached`**：winit 0.30
   把 `ResumeTime` 改名为 `ResumeTimeReached`，eframe 0.37 match 新名字。
5. **`ActiveEventLoop: HasDisplayHandle`**：eframe 把 `&ActiveEventLoop` 强转
   `&dyn HasDisplayHandle` 建 wgpu surface。stub 让 `ActiveEventLoop` 和
   `OwnedDisplayHandle` 都实现 `HasDisplayHandle`，`display_handle()` 返回
   `Err(Unavailable)`（OHOS 的 surface 来自 `NativeWindow`，不来自 winit）。
6. **`OwnedDisplayHandle: Clone`**：eframe `Box<dyn EguiDisplayHandle>` 要求 Clone。
7. **`WindowEvent` 30 个变体**：从真实 winit `event.rs` 逐字提取（含
   `PinchGesture` / `DoubleTapGesture` / `AxisMotion` / `ThemeChanged` / `Occluded`
   / `PanGesture` / `ModifiersChanged` / `ImeResetCompleted` / `Moved` /
   `ActivationTokenDone`），egui-winit 的穷尽 match 要求全部存在。
8. **`run_app_on_demand` / `pump_app_events`**：trait 需泛化到 `EventLoop<T>` 而非
   仅 `EventLoop<()>`——用 `type UserEvent = T` 关联类型 + blanket impl。
9. **`nm_register_func` 必须是 C 函数指针**：lambda 即使无捕获也不被接受为
   `napi_addon_register_func`，改成普通 `extern "C"` 函数。

## 待完成

1. **真实 MaterialCraftApp UI**: 当前 render.rs 是占位 UI (heading + device info)，
   需接入 `materialcraft-ui-egui` 的 `MaterialCraftApp`（用宿主缝
   `headless(session, ui)` + `step(&ctx)` + `draw(&mut ui)`）
2. **触控/手写笔输入**: 需要完整的触控事件处理 (bridge.cpp 的 `OnDispatchTouch`
   目前是空壳，需转发到 Rust 的 `mc_input`)
3. **文件导入/导出**: .sbs 格式的打开和保存 (`mc_open` / `mc_drop` / `mc_command`
   FFI 已导出，ArkTS 侧需接 StartAbility-for-result / 文件选择器)
4. **系统字体注入**: 中文字体支持
5. **签名配置**: `.p7b` 未生成——需 DevEco Studio 登录华为开发者账号自动签名
   （`Provisionsigntool sign` 需 username/password 服务端签发，无法无头完成）
6. **真机测试**: 渲染效果、交互、文件操作

## 注意事项

- MaterialCraft 使用 `eframe` + `winit` 作为桌面窗口框架，鸿蒙端通过 winit stub
  绕过 eframe 直接用 wgpu + egui-wgpu
- 上游 `materialcraft-ui-egui` 的 `MaterialCraftApp` 需要暴露 egui 上下文给原生层驱动
- 版本完全跟随上游 0.4.1，不自行另立版本体系
- **Hvigor 无头构建要点**：`hvigorw` 引导脚本会用 `resolve(__dirname, "..")` 把
  `node_modules/@ohos/hvigor` 软链到 `<hvigorw.js 所在目录>/..`。无头构建时需把
  DevEco 的 `hvigor` / `hvigor-ohos-plugin` 包复制到该父目录，并用 PowerShell
  `New-Item -ItemType Junction` 建 junction（git-bash 的 `ln -s` 在 Windows 上
  `Operation not permitted`）。`PackageHap` 任务还需把 DevEco 的 `jbr/bin` 加入 PATH。
