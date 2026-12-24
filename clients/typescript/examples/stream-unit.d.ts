// Types of stream-unit.js for the tests.

export declare const UNIT_HEADER_BYTES: number;

export declare function parseUnit(message: ArrayBuffer): {
  key: boolean;
  index: number;
  timestamp: number;
  data: Uint8Array<ArrayBuffer>;
};
