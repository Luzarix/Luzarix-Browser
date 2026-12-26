/** The profile editor's calls: a whole profile, saving changed sections, the validator, the catalogue. */

import { call } from "./invoke";
import type { Catalog, DeviceModel, OsName, Profile, ProfileInfo, ProfileSections, ValidationReport } from "./types";

export const editorApi = {
  get: (id: string) => call<ProfileInfo>("profile_get", { id }),
  /** Saves `sections` if the stored profile is still at `revision` (else a `conflict` error). */
  save: (id: string, revision: number, sections: ProfileSections) =>
    call<ProfileInfo>("profile_save", { params: { profile: id, if_revision: revision, ...sections } }),
  validate: (device: DeviceModel, locale?: Profile["locale"], network?: Profile["network"], exitCountry?: string, profile?: string) =>
    call<ValidationReport>("fingerprint_validate", { params: { device, locale, network, exit_country: exitCountry, profile } }),
  /** The catalogue of `os`; without one, of this computer's. */
  catalog: (os?: OsName) =>
    call<Partial<Catalog>>("fingerprint_catalog", { params: { os } }).then((list): Catalog => ({ sets: list.sets ?? [], keyboards: list.keyboards ?? [], classes: list.classes ?? [] })),
};
