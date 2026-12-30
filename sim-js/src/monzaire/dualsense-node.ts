/**
 * The DualSense from Node: LibreCorsa's feedback (`dualsense-feedback.ts`: adaptive triggers, rev lights, lightbar,
 * mic LED, rumble emulation) sent over node-hid with LibreCorsa's report builder (`dualsense-protocol.ts`), in place
 * of its WebHID transport. The HD haptics synth runs in the game (Rust, on the pad's USB audio): this hands it the
 * synth's levels each frame.
 */
import type { CarTelemetry } from '@/types/f1';
import type { DualSenseSettings } from '@/lib/settings/player-settings';
import { DualSenseFeedback, type DualSenseFrame } from '@/lib/sim/dualsense-feedback';
import {
  buildCommonBlock,
  buildOutputReport,
  EMPTY_OUTPUT,
  isDualSenseIds,
  parseFeatureVersion,
  usesVibrationV2,
  DS_FIRMWARE_FEATURE_REPORT_ID,
  TRIGGER_OFF,
  type DualSenseTransport,
} from '@/lib/input/dualsense-protocol';

/** LibreCorsa's defaults, turned up: Monzaire's player wants every detail through the pad */
export const MONZAIRE_DUALSENSE_DEFAULTS: DualSenseSettings = {
  adaptiveTriggers: true,
  triggerStrength: 1,
  rumbleStrength: 1.3,
  hdHaptics: true,
  hapticStrength: 1.35,
  engineHaptics: 0.45,
  lightbar: 'revs',
  revLeds: true,
} as DualSenseSettings;

const RETRY_MS = 2000;

/** The live settings (the menu changes them) */
export const MONZAIRE_DUALSENSE: DualSenseSettings = { ...MONZAIRE_DUALSENSE_DEFAULTS };

export class NodeDualSense {
  private hid: any = null;
  private dev: any = null;
  private transport: DualSenseTransport = 'usb';
  private vibrationV2 = true;
  private seq = 0;
  private setupSent = false;
  private retryAt = 0;
  private readonly feedback = new DualSenseFeedback();
  /** The game's HD haptics stream is playing on the pad (it then leaves the rumble emulation off) */
  hdHaptics = false;
  status = 'no DualSense';

  constructor() {
    try {
      // eslint-disable-next-line @typescript-eslint/no-require-imports
      this.hid = require('node-hid');
    } catch {
      this.status = 'node-hid missing: run npm install in sim-js';
    }
  }

  private open(): boolean {
    if (this.dev) return true;
    const now = Date.now();
    if (!this.hid || now < this.retryAt) return false;
    this.retryAt = now + RETRY_MS;
    const matches = this.hid.devices().filter((d: any) => isDualSenseIds(d.vendorId, d.productId));
    const info = matches.find((d: any) => d.usagePage === 1 && d.usage === 5) ?? matches[0];
    if (!info) return false;
    try {
      // Shared, never exclusive: macOS would otherwise seize the pad and the game would get no buttons or sticks
      this.dev = new this.hid.HID(info.path, { nonExclusive: true });
      // Bluetooth DualSense HID reports no USB interface number
      this.transport = info.interface === -1 || /bluetooth/i.test(String(info.path)) ? 'bluetooth' : 'usb';
      let version: number | null = null;
      try {
        const f: number[] = this.dev.getFeatureReport(DS_FIRMWARE_FEATURE_REPORT_ID, 64);
        version = parseFeatureVersion(new DataView(Uint8Array.from(f).buffer));
      } catch {
        /* older firmware or the report not readable: the original rumble mode */
      }
      this.vibrationV2 = usesVibrationV2(info.productId, version);
      this.seq = 0;
      this.setupSent = false;
      this.dev.on?.('error', () => this.close());
      this.status = `DualSense on ${this.transport}`;
      process.stderr.write(`Monzaire: ${this.status}\n`);
      return true;
    } catch (e) {
      this.dev = null;
      this.status = `DualSense found but could not be opened: ${e}`;
      return false;
    }
  }

  private close() {
    try {
      this.dev?.close();
    } catch {
      /* gone already */
    }
    this.dev = null;
    this.feedback.reset();
  }

  get usb(): boolean {
    return !!this.dev && this.transport === 'usb';
  }

  private send(output: DualSenseFrame['output']) {
    if (!this.dev) return;
    const block = buildCommonBlock(output, { vibrationV2: this.vibrationV2, lightbarSetup: !this.setupSent });
    this.setupSent = true;
    const { reportId, data } = buildOutputReport(block, this.transport, this.seq);
    this.seq = (this.seq + 1) & 0x0f;
    try {
      this.dev.write([reportId, ...data]);
    } catch {
      this.close();
    }
  }

  /** One frame of feedback; returns the HD haptics levels for the game's synth (null: no pad) */
  frame(t: CarTelemetry, dtS: number, driving: boolean): DualSenseFrame | null {
    if (!this.open()) return null;
    const f = this.feedback.frame({
      telemetry: t,
      dtS,
      driving,
      rumbleOn: true,
      settings: MONZAIRE_DUALSENSE,
      triggerSlipAlwaysOn: false,
      driverColor: '#1b2a6b',
      hdHaptics: this.hdHaptics && this.transport === 'usb',
      vehicle: 'lc26',
    });
    this.send(f.output);
    return f;
  }

  /** The menu's DualSense settings (see `configure` in entry.ts) */
  configure(o: Record<string, any>) {
    const s = MONZAIRE_DUALSENSE as any;
    for (const k of ['triggerStrength', 'rumbleStrength', 'hapticStrength', 'engineHaptics']) {
      if (typeof o[k] === 'number') s[k] = Math.max(0, Math.min(1.5, o[k]));
    }
    for (const k of ['adaptiveTriggers', 'revLeds']) if (typeof o[k] === 'boolean') s[k] = o[k];
    if (o.lightbar === 'revs' || o.lightbar === 'driver' || o.lightbar === 'off') s.lightbar = o.lightbar;
  }

  /** Triggers free, motors still (on quit) */
  quiet() {
    if (!this.dev) return;
    this.send({ ...EMPTY_OUTPUT, rumble: { low: 0, high: 0 }, leftTrigger: TRIGGER_OFF, rightTrigger: TRIGGER_OFF, playerLeds: 0 });
  }
}
