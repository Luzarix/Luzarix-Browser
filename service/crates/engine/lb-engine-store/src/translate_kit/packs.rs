//! Chrome's language packs for on-device translation, as Chromium 159 knows them
//! (`components/on_device_translation/public/language_pack.h`):
//! - the table follows `LanguagePackKey` and `kLanguagePackComponentConfigMap`; a pack's app id is the first half of
//!   its `public_key_sha` written with the letters `a`–`p`, as `crx_file::id_util::GenerateIdFromHash` writes it;
//! - a pack's folder is `GetPackageInstallDirName`: the two codes in the order of `en` against the other code
//!   (`ar_en`, `en_es`, `en_zh-Hant`);
//! - a language tag is read as `GetBestFitLanguageCode` of `components/on_device_translation/service_controller.cc`
//!   reads it: `he` is `iw`, Taiwan and Hong Kong Chinese are `zh-Hant`, then the longest supported prefix.

/// A language pack: English and one other language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pack {
    /// The other language, as Chrome names it (`es`, `iw`, `zh-Hant`).
    pub language: &'static str,
    /// Its folder, Chrome's name of the pair (`en_es`).
    pub folder: &'static str,
    /// Chromium's app id of the pack's component.
    pub app_id: &'static str,
}

const fn pack(language: &'static str, folder: &'static str, app_id: &'static str) -> Pack {
    Pack {
        language,
        folder,
        app_id,
    }
}

/// Every pack of Chromium 159, in the order of `LanguagePackKey`.
pub static PACKS: [Pack; 38] = [
    pack("es", "en_es", "gdlnbajieokkmdlodloaihlkadfnhngo"),
    pack("ja", "en_ja", "hnccddhebmkigcfihhnmiiihcnaogoel"),
    pack("ar", "ar_en", "kbldghpffkikpmblkdbdimklmmaeanni"),
    pack("bn", "bn_en", "gcgpgjdbjmhipdjcdamnimgmoippnhga"),
    pack("de", "de_en", "nhffhdkoepefheklonindbljcknflfij"),
    pack("fr", "en_fr", "ofkcffpbcaakldapkmiecpmeaodlllaj"),
    pack("hi", "en_hi", "kjibnilmanbnnpcikehjdgdgjlpfeobk"),
    pack("it", "en_it", "nhmdeafjdeffgbboijjodjdhaelgejhf"),
    pack("ko", "en_ko", "ocamipjognddagdmgnnmbmjpiofhflmg"),
    pack("nl", "en_nl", "hnlhbegaehnknjkkfnollpgneifbfecg"),
    pack("pl", "en_pl", "baaddaoloeipefpdkmhdbhimjlchedib"),
    pack("pt", "en_pt", "mndbendcgoajojbgmkaeelmjjlhghhmc"),
    pack("ru", "en_ru", "dbognndpjnignbdnlokipljnjdbcnfmc"),
    pack("th", "en_th", "hdkljccjjbokdbiheoaglfgfgehmjici"),
    pack("tr", "en_tr", "mfhfbnfadoihkpknclkbboebaeiehhko"),
    pack("vi", "en_vi", "ldppiokheeeamomekaemmlkimhjcpcaf"),
    pack("zh", "en_zh", "boeedobmjjddfgncfnmnehcemjbfpfbk"),
    pack("zh-Hant", "en_zh-Hant", "oifanphnjjopjacopaenkfgmmiljeael"),
    pack("bg", "bg_en", "gmnpfhfpjjiocelbjjjpmijjofnanjom"),
    pack("cs", "cs_en", "lbmeokdplfmplkhjdaonkmcgigleoelk"),
    pack("da", "da_en", "adonpieeiekkjobdnccpogplgnccalka"),
    pack("el", "el_en", "cjkajjkngedpcdiijaamkjhlgmdcgkhf"),
    pack("fi", "en_fi", "jclhlllhmhknicfljepnlkedfbfjabmp"),
    pack("hr", "en_hr", "gkbkhiijefcldcpbogcdcgjoiehafdfd"),
    pack("hu", "en_hu", "peoopjgpdmjgcemdgolpginmgppbanfi"),
    pack("id", "en_id", "kbahpfchlnfkihbpndeoeedfjhebmgfi"),
    pack("iw", "en_iw", "dbcikpejoagodimicbphagnjknfbcbad"),
    pack("lt", "en_lt", "odgannijoedohkckgdmgnmhjenghhghp"),
    pack("no", "en_no", "mhmooleibgjoeoiipjpobfbpghjcbnhc"),
    pack("ro", "en_ro", "akcpoldmkmpdgelpfacpjmppmhbhibam"),
    pack("sk", "en_sk", "peojcbbbefkoakampgbphmgkhcojhlgp"),
    pack("sl", "en_sl", "obfpkbplddllecofacibgiampamhmnop"),
    pack("sv", "en_sv", "phppmkedplcomneenplhmckgikgggido"),
    pack("uk", "en_uk", "oaiebebcclmolalmgkdmmcahgaicgdbe"),
    pack("kn", "en_kn", "fmjnecdbmkpejhcbpilmhhfeiiedgfpd"),
    pack("ta", "en_ta", "klpafgpkajpogpeadaohafpbfagodogm"),
    pack("te", "en_te", "mhbmcadbckdpoigglickhohhdfmfphak"),
    pack("mr", "en_mr", "foibpampdflmjlfiahpjemcfaaceiief"),
];

/// The pairs every service keeps whatever its profiles speak: English with Spanish and with French.
pub const ALWAYS: [&str; 2] = ["es", "fr"];

/// The pack whose folder is `folder`.
pub fn by_folder(folder: &str) -> Option<&'static Pack> {
    PACKS.iter().find(|pack| pack.folder == folder)
}

fn by_language(language: &str) -> Option<&'static Pack> {
    PACKS.iter().find(|pack| pack.language == language)
}

/// Chrome's reading of a Chinese tag (`SwitchLanguageCodeForChinese`).
fn chinese(tag: &str) -> Option<&'static str> {
    match tag.to_ascii_lowercase().as_str() {
        "zh-cn" | "zh-hans-cn" | "cmn-hans-cn" => Some("zh"),
        "zh-tw" | "zh-hant-tw" | "cmn-hant-tw" | "zh-hk" | "zh-hant-hk" | "cmn-hant-hk" => {
            Some("zh-Hant")
        }
        _ => None,
    }
}

/// The pack a language tag (`ru-RU`, `zh-Hant-TW`) needs for translations from and to English; none for English and
/// for languages Chrome has no pack of.
pub fn pack_of(tag: &str) -> Option<&'static Pack> {
    let hebrew = match tag.split_once('-') {
        Some(("he", rest)) => format!("iw-{rest}"),
        _ if tag == "he" => "iw".to_string(),
        _ => tag.to_string(),
    };
    let tag = chinese(&hebrew).map_or(hebrew, str::to_string);
    let mut prefix = tag.as_str();
    loop {
        if prefix == "en" {
            return None;
        }
        if let Some(pack) = by_language(prefix) {
            return Some(pack);
        }
        prefix = &prefix[..prefix.rfind('-')?];
    }
}

/// The packs for profiles speaking `languages`: [`ALWAYS`] first, then each language's pack, each once.
pub fn wanted<'a>(languages: impl IntoIterator<Item = &'a str>) -> Vec<&'static Pack> {
    let mut packs: Vec<&'static Pack> = ALWAYS.iter().filter_map(|l| by_language(l)).collect();
    for pack in languages.into_iter().filter_map(pack_of) {
        if !packs.contains(&pack) {
            packs.push(pack);
        }
    }
    packs
}
