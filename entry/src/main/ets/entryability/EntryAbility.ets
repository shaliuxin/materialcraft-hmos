import { AbilityConstant, Configuration, UIAbility, Want } from '@kit.AbilityKit';
import { window } from '@kit.ArkUI';
import { BusinessError } from '@kit.BasicServicesKit';
import native from 'libmaterialcraft.so';

export default class EntryAbility extends UIAbility {
  onCreate(want: Want, _launchParam: AbilityConstant.LaunchParam): void {
    console.info('MaterialCraft native ability created');
  }

  onNewWant(want: Want): void {
    console.info('MaterialCraft onNewWant');
  }

  onConfigurationUpdate(newConfig: Configuration): void {
    console.info(`MaterialCraft config update: ${newConfig.language}`);
  }

  onForeground(): void {
    try { native.active(true); } catch (e) {
      console.error(`MaterialCraft active(true) failed: ${e}`);
    }
  }

  onBackground(): void {
    try { native.active(false); } catch (e) {
      console.error(`MaterialCraft active(false) failed: ${e}`);
    }
  }

  onWindowStageCreate(windowStage: window.WindowStage): void {
    windowStage.loadContent('pages/Index', (error: BusinessError) => {
      if (error.code) {
        console.error(`MaterialCraft page failed: ${error.code} ${error.message}`);
        return;
      }
      console.info('MaterialCraft page loaded');
    });
  }

  onWindowStageDestroy(): void {
    console.info('MaterialCraft window destroyed');
  }
}
