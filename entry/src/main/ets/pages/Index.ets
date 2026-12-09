import native from 'libmaterialcraft.so';
import { common } from '@kit.AbilityKit';
import { display } from '@kit.ArkUI';
import { inputMethod } from '@kit.IMEKit';
import { i18n } from '@kit.LocalizationKit';
import { picker, fileIo } from '@kit.CoreFileKit';

class NativeConfig {
  files: string;
  documents: string;
  scale: number;
  language: string;
  deviceType: string;
  widthVp: number;
  constructor(files: string, documents: string, scale: number, language: string,
              deviceType: string, widthVp: number) {
    this.files = files; this.documents = documents; this.scale = scale;
    this.language = language; this.deviceType = deviceType; this.widthVp = widthVp;
  }
}

class NativeMessage { kind: string = ''; text: string = ''; }

// A native file-dialog request (File menu Open/Save/Import, export destination, ...) as the
// engine describes it to the host, so the host can pick the right picker for the kind.
class McDialog { kind: string = ''; fileName: string = ''; title: string = ''; }

@Entry
@Component
struct Index {
  // ---- Soft keyboard (InputMethod framework) ----
  private imeController: inputMethod.InputMethodController | undefined = undefined;
  private imeAttached: boolean = false;
  private imeInComposition: boolean = false;
  private imeBound: boolean = false;
  // The destination URI the user chose when saving; filled in by the native `file.saved` signal
  // so the sandbox copy can be moved into the user's folder once the engine finishes writing.
  private pendingSaveTarget: string = '';

  aboutToAppear(): void {
    try {
      const win = this.getUIContext().getHostContext() as common.UIAbilityContext;
      const displayInfo: display.Display | undefined = AppStorage.get<display.Display>('displayInfo');
      const deviceType: string = displayInfo === undefined
        ? '2in1'
        : (displayInfo.orientation === display.Orientation.LANDSCAPE ? '2in1' : 'phone');
      // Device density (px per vp), e.g. 288 DPI -> 1.8. egui lays out in logical points, so
      // without the real density the whole editor renders ~1.8x too small on a high-DPI tablet
      // and every element is mis-scaled. Query it synchronously; fall back to the cached
      // displayInfo, then to 1.0.
      let uiScale = 1.0;
      try {
        const d = display.getDefaultDisplaySync();
        if (d.densityPixels > 0) {
          uiScale = d.densityPixels;
        } else if (d.densityDPI > 0) {
          uiScale = d.densityDPI / 160;
        }
      } catch (de) {
        const stored = displayInfo === undefined ? 0 : displayInfo.densityDPI;
        if (stored > 0) { uiScale = stored / 160; }
      }
      console.info(`MaterialCraft MC-RENDER: device density -> egui scale=${uiScale}`);
      const config = new NativeConfig(
        win.filesDir ?? '',
        win.tempDir ?? '',
        uiScale,
        systemLanguage(),
        deviceType,
        displayInfo?.width ?? 1280,
      );
      native.init(JSON.stringify(config), (id: number, message: string, data: ArrayBuffer): void => {
        this.receive(id, message, data);
      });
    } catch (e) {
      console.error(`MaterialCraft native init failed: ${e}`);
    }
  }

  private getAbilityCtx(): common.UIAbilityContext | undefined {
    try {
      return this.getUIContext().getHostContext() as common.UIAbilityContext;
    } catch (e) {
      console.warn(`MaterialCraft: no ability context: ${e}`);
      return undefined;
    }
  }

  // Route a native → platform request. Handles:
  //  - `ime`        : show/hide the soft keyboard when a text field owns focus
  //  - `close`      : the app confirmed exit -> terminate the ability
  //  - `file.saved` : a save finished in the sandbox -> copy it to the user's chosen location
  private receive(id: number, message: string, data: ArrayBuffer): void {
    void data;
    try {
      const request = JSON.parse(message) as NativeMessage;
      console.info(`MaterialCraft native ${request.kind}: ${request.text}`);
      if (request.kind === 'ime') {
        this.setImeKeyboard(request.text === 'show');
      } else if (request.kind === 'close') {
        this.terminateApp();
      } else if (request.kind === 'file.saved') {
        this.finishSaveCopy(request.text);
      } else if (request.kind === 'mcfile.pick') {
        this.pickFile(id, request.text);
      } else if (id > 0) {
        // Every request (id > 0) must get a reply, or the Rust worker blocks forever waiting for
        // one. Unknown ones reply "not supported" instead of being silently dropped.
        native.reply(id, false, 'unsupported', new ArrayBuffer(0));
      }
    } catch (e) {
      console.warn(`MaterialCraft message parse failed: ${e}`);
    }
  }

  // Handle a native file-dialog request (from the egui File menu / Explorer / export window) by
  // showing the matching system picker, then replying with a sandbox path the engine can read
  // (open/import) or write (save). For saves we remember the user's target URI so the `file.saved`
  // signal later copies the engine's sandbox output into the user's location.
  private pickFile(id: number, payloadJson: string): void {
    const ctx = this.getAbilityCtx();
    if (!ctx) {
      native.reply(id, false, 'no ability context', new ArrayBuffer(0));
      return;
    }
    let kind = 'open';
    let fileName = '';
    try {
      const dialog = JSON.parse(payloadJson) as McDialog;
      if (dialog && dialog.kind) {
        kind = dialog.kind;
      }
      if (dialog && dialog.fileName) {
        fileName = dialog.fileName;
      }
    } catch (e) {
      console.warn(`MaterialCraft mcfile.pick parse failed: ${e}`);
    }
    const vp = new picker.DocumentViewPicker();
    if (kind === 'save') {
      const options: picker.DocumentSaveOptions = { newFileNames: [fileName || 'materialcraft.sbs'] };
      vp.save(options).then((uris: Array<string>): void => {
        if (!uris || uris.length === 0) {
          native.reply(id, false, 'cancelled', new ArrayBuffer(0));
          return;
        }
        this.pendingSaveTarget = uris[0];
        const sandbox = `${ctx.filesDir}/mc_export.${this.extOf(fileName)}`;
        native.reply(id, true, sandbox, new ArrayBuffer(0));
        console.info(`MaterialCraft menu save target ${uris[0]} -> sandbox ${sandbox}`);
      }).catch((e: Error): void => {
        native.reply(id, false, 'cancelled', new ArrayBuffer(0));
      });
    } else if (kind === 'folder') {
      // This DocumentViewPicker API set has no dedicated folder picker, so hand the engine a
      // writable sandbox folder so folder-based exports can still run (retrieval is best-effort).
      const folder = `${ctx.filesDir}/mc_export_dir`;
      native.reply(id, true, folder, new ArrayBuffer(0));
      console.info(`MaterialCraft menu folder -> sandbox ${folder}`);
    } else {
      const options: picker.DocumentSelectOptions = { maxSelectNumber: 1 };
      vp.select(options).then((uris: Array<string>): void => {
        if (!uris || uris.length === 0) {
          native.reply(id, false, 'cancelled', new ArrayBuffer(0));
          return;
        }
        try {
          const sandbox = `${ctx.filesDir}/mc_import.${this.extOf(fileName)}`;
          this.copyFileTo(uris[0], sandbox);
          native.reply(id, true, sandbox, new ArrayBuffer(0));
          console.info(`MaterialCraft menu open ${uris[0]} -> sandbox ${sandbox}`);
        } catch (e) {
          console.error(`MaterialCraft menu open copy failed: ${e}`);
          native.reply(id, false, 'copy failed', new ArrayBuffer(0));
        }
      }).catch((e: Error): void => {
        native.reply(id, false, 'cancelled', new ArrayBuffer(0));
      });
    }
  }

  // The extension of a suggested file name (for the sandbox temp file name), defaulting to `.sbs`
  // so a package save keeps its `.sbs`/`.mcraft` type; bitmap/vector imports are content-sniffed so
  // the temp extension is harmless there.
  private extOf(fileName: string): string {
    if (!fileName) {
      return 'sbs';
    }
    const idx = fileName.lastIndexOf('.');
    if (idx < 0 || idx === fileName.length - 1) {
      return 'sbs';
    }
    const ext = fileName.substring(idx + 1);
    return ext.length > 0 ? ext : 'sbs';
  }

  // ---- 关窗确认（close confirmation）----
  // 触发宿主关闭；原生层把请求注入为 egui 的 Close 事件，App 若检测到未保存内容会弹出
  // Save / Discard / Cancel 提示。用户选择后，原生层回发 `close` 信号，这里据此退出。
  private requestClose(): void {
    try {
      native.requestClose();
    } catch (e) {
      console.error(`MaterialCraft requestClose failed: ${e}`);
    }
  }

  private terminateApp(): void {
    const ctx = this.getAbilityCtx();
    if (!ctx) {
      return;
    }
    try {
      ctx.terminateSelf();
    } catch (e) {
      console.error(`MaterialCraft terminateSelf failed: ${e}`);
    }
  }

  // ---- 打开 .sbs（import）----
  // 选择器给出 URI；鸿蒙沙箱无法直接被 Rust std::fs 读取，故先把文件复制进沙箱，
  // 再用该沙箱路径调用引擎的 file.open。
  private openSbsFile(): void {
    const ctx = this.getAbilityCtx();
    if (!ctx) {
      return;
    }
    const vp = new picker.DocumentViewPicker();
    const options: picker.DocumentSelectOptions = { maxSelectNumber: 1 };
    vp.select(options).then((uris: Array<string>): void => {
      if (!uris || uris.length === 0) {
        return;
      }
      try {
        const dest = `${ctx.filesDir}/mc_import.sbs`;
        this.copyFileTo(uris[0], dest);
        native.runCommand('file.open', JSON.stringify({ path: dest }));
        console.info(`MaterialCraft opened ${dest}`);
      } catch (e) {
        console.error(`MaterialCraft open failed: ${e}`);
      }
    }).catch((e: Error): void => {
      console.warn(`MaterialCraft open picker cancelled/failed: ${e.message}`);
    });
  }

  // ---- 保存 .sbs（export）----
  // 选择器给出目标 URI；引擎把内容写入沙箱固定路径，`file.saved` 到达后再复制进目标位置。
  private saveSbsFile(): void {
    const ctx = this.getAbilityCtx();
    if (!ctx) {
      return;
    }
    const vp = new picker.DocumentViewPicker();
    const options: picker.DocumentSaveOptions = {
      newFileNames: ['materialcraft.sbs'],
    };
    vp.save(options).then((uris: Array<string>): void => {
      if (!uris || uris.length === 0) {
        return;
      }
      this.pendingSaveTarget = uris[0];
      const dest = `${ctx.filesDir}/mc_export.sbs`;
      native.runCommand('file.save', JSON.stringify({ path: dest }));
      console.info(`MaterialCraft saving to sandbox ${dest}, target ${uris[0]}`);
    }).catch((e: Error): void => {
      console.warn(`MaterialCraft save picker cancelled/failed: ${e.message}`);
    });
  }

  private finishSaveCopy(sandboxPath: string): void {
    const target = this.pendingSaveTarget;
    this.pendingSaveTarget = '';
    if (target === '') {
      return;
    }
    try {
      // 目标是选择器返回的 file:// URI：copyFileSync 只认普通路径，会报 "No such file or directory"。
      // 用 fileIo.open（接受 file:// URI）打开两端再按块拷贝，即可写入用户选定的位置。
      this.copyFileTo(sandboxPath, target);
      console.info(`MaterialCraft saved to ${target}`);
    } catch (e) {
      console.error(`MaterialCraft save copy failed: ${e}`);
    }
  }

  // 在任意「路径或 file:// URI」之间按块拷贝。两端都用 fileIo.open 打开（open 同时接受
  // 沙箱绝对路径与 file:// 授权 URI），从而覆盖 导入(URI→沙箱) 与 导出(沙箱→URI) 两个方向。
  private copyFileTo(src: string, dst: string): void {
    const srcFile = fileIo.openSync(src, fileIo.OpenMode.READ_ONLY);
    let dstFile: fileIo.File | undefined = undefined;
    try {
      dstFile = fileIo.openSync(dst,
        fileIo.OpenMode.READ_WRITE | fileIo.OpenMode.CREATE | fileIo.OpenMode.TRUNC);
      const buf = new ArrayBuffer(128 * 1024);
      let n = fileIo.readSync(srcFile.fd, buf);
      while (n > 0) {
        fileIo.writeSync(dstFile.fd, buf, { length: n });
        n = fileIo.readSync(srcFile.fd, buf);
      }
      fileIo.closeSync(dstFile);
      dstFile = undefined;
    } finally {
      fileIo.closeSync(srcFile);
      if (dstFile !== undefined) {
        try { fileIo.closeSync(dstFile); } catch (ce) { void ce; }
      }
    }
  }

  // ---- 中文输入法（IME）----
  // 鸿蒙软键盘中文输入法走 InputMethod 框架，不经 XComponent 原始按键事件
  // （参考 SolidCraft 真机验证过的方案）。
  private imeControllerOrGet(): inputMethod.InputMethodController | undefined {
    if (this.imeController) {
      return this.imeController;
    }
    try {
      const controller: inputMethod.InputMethodController = inputMethod.getController();
      this.imeController = controller;
      return controller;
    } catch (error) {
      console.error(`MaterialCraft IME controller failed: ${(error as Error).message}`);
      return undefined;
    }
  }

  private bindImeListeners(controller: inputMethod.InputMethodController): void {
    if (this.imeBound) {
      return;
    }
    try {
      // insertText=已确认上屏文本；setPreviewText=拼音组合态；finishTextPreview=组合结束；
      // deleteLeft=退格（组合态内由键盘自行处理）；sendFunctionKey=回车。
      // commit=已确认上屏，语义即组合结束；在此复位组合标志，防止系统不触发
      // finishTextPreview 时 imeInComposition 卡死 true、吞掉所有退格事件。
      controller.on('insertText', (text: string): void => {
        this.imeInComposition = false;
        this.sendIme('commit', text);
      });
      controller.on('setPreviewText', (text: string, _range: inputMethod.Range): void => {
        this.imeInComposition = (text.length > 0);
        this.sendIme('preedit', text);
      });
      controller.on('finishTextPreview', (): void => {
        this.imeInComposition = false;
        this.sendIme('preedit', '');
      });
      controller.on('deleteLeft', (length: number): void => {
        console.info(`MC-IME deleteLeft len=${length} comp=${this.imeInComposition}`);
        if (!this.imeInComposition) { this.sendIme('delete', String(length)); }
      });
      controller.on('sendFunctionKey', (_key: inputMethod.FunctionKey): void => { this.sendIme('enter', ''); });
      this.imeBound = true;
      console.info('MaterialCraft IME listeners bound');
    } catch (error) {
      console.warn(`MaterialCraft IME bind failed: ${(error as Error).message}`);
    }
  }

  private sendIme(op: string, text: string): void {
    try {
      native.input(JSON.stringify({ kind: 'ime', op, text }));
    } catch (e) {
      console.warn(`MaterialCraft sendIme failed: ${e}`);
    }
  }

  private imeTextConfig(): inputMethod.TextConfig {
    return {
      inputAttribute: {
        textInputType: inputMethod.TextInputType.TEXT,
        enterKeyType: inputMethod.EnterKeyType.NEWLINE,
        consumeKeyEvents: true,
      },
    };
  }

  private async setImeKeyboard(show: boolean): Promise<void> {
    const controller = this.imeControllerOrGet();
    if (!controller) {
      return;
    }
    if (show) {
      try {
        this.getUIContext().getFocusController().requestFocus('materialcraft-ime-anchor');
      } catch (error) {
        console.warn(`MaterialCraft IME anchor focus failed: ${(error as Error).message}`);
      }
      try {
        await controller.attach(true, this.imeTextConfig());
        this.imeAttached = true;
      } catch (error) {
        console.warn(`MaterialCraft IME attach failed: ${(error as Error).message}`);
      }
      if (this.imeAttached) {
        this.bindImeListeners(controller);
        try {
          await controller.showTextInput(inputMethod.RequestKeyboardReason.TOUCH);
        } catch (error) {
          console.warn(`MaterialCraft IME show failed: ${(error as Error).message}`);
        }
      }
    } else {
      this.imeInComposition = false;
      try {
        if (this.imeAttached) { await controller.hideTextInput(); }
      } catch (error) {
        console.warn(`MaterialCraft IME hide failed: ${(error as Error).message}`);
      }
      try {
        if (this.imeAttached) { await controller.detach(); }
      } catch (detachErr) {
        // 未绑定 / 重复 detach：忽略。
        void detachErr;
      }
      this.imeAttached = false;
    }
  }

  build() {
    Stack() {
      XComponent({
        id: 'materialcraft_surface',
        type: XComponentType.SURFACE,
        libraryname: 'materialcraft',
      })
        .width('100%')
        .height('100%')
        .id('materialcraft-editor')
        .focusable(true)
        .defaultFocus(true)
        .onDisAppear((): void => {
          try { native.close(); } catch (e) {
            console.error(`MaterialCraft close failed: ${e}`);
          }
        })
      // 隐藏的 IME 锚点：输入法框架只认「获得焦点的编辑组件」为可输入位置，attach 前必须先聚焦它。
      Text('')
        .id('materialcraft-ime-anchor')
        .focusable(true)
        .width(1)
        .height(1)
        .opacity(0)
        .hitTestBehavior(HitTestMode.None)
      // 宿主工具条：打开 / 保存 .sbs、关窗（触发未保存确认）。用透明 Column 把按钮压到左下角，
      // Blank 让其余区域不响应点击（HitTestMode.Transparent 使手势穿透到下层 Surface）。
      Column() {
        Blank()
        Row({ space: 8 }) {
          Button('打开 .sbs')
            .fontColor('#E8E8E8')
            .fontSize(13)
            .height(28)
            .padding({ left: 10, right: 10 })
            .backgroundColor('#3A3A3A')
            .onClick((): void => { this.openSbsFile(); })
          Button('保存 .sbs')
            .fontColor('#E8E8E8')
            .fontSize(13)
            .height(28)
            .padding({ left: 10, right: 10 })
            .backgroundColor('#3A3A3A')
            .onClick((): void => { this.saveSbsFile(); })
          Button('✕')
            .fontColor('#F0F0F0')
            .fontSize(15)
            .width(32)
            .height(28)
            .backgroundColor('#4A4A4A')
            .onClick((): void => { this.requestClose(); })
        }
        .margin({ left: 12, bottom: 12 })
      }
      .width('100%')
      .height('100%')
      .hitTestBehavior(HitTestMode.Transparent)
    }
    .width('100%')
    .height('100%')
    .backgroundColor('#262626')
  }
}

// 系统语言（BCP-47，如 "zh-Hans-CN"）→ 传给原生层。上游仅 en/ar 有译文，其余回退英文。
function systemLanguage(): string {
  try {
    return i18n.System.getSystemLanguage();
  } catch (e) {
    return 'zh';
  }
}
