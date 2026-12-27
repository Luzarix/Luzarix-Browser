//! `fingerprint.catalog.list`: the GPU, font and voice sets a profile can pin, the keyboards it can have, the kinds of
//! computers it can be.

use std::sync::Arc;

use lb_api::methods::fingerprint::catalog_list::{
    CatalogKind, CatalogList, CatalogListParams, CatalogSet, FingerprintCatalogList,
};
use lb_catalog::Catalog;
use lb_catalog::collected::gpu_name;
use lb_catalog::family::card_of;
use lb_catalog::records::gpu::GpuSetRecord;
use lb_catalog::records::{Origin, Source};
use lb_profile_schema::CatalogRef;
use lb_profile_schema::device::keyboard::KeyboardLayout;
use lb_server::{CallContext, MethodTable};

use crate::errors::ApiResult;
use crate::fingerprint::host_os;
use crate::service::Service;

pub(crate) fn register(table: &mut MethodTable, service: &Arc<Service>) {
    let service = service.clone();
    table.register::<FingerprintCatalogList, _, _>(move |context, params| {
        let service = service.clone();
        async move { handle(&service, &context, params) }
    });
}

fn provenance(source: &Source) -> String {
    let origin = match source.origin {
        Origin::Public => "public source",
        Origin::OwnerDevice => "the owner's device",
        Origin::ThisComputer => "read on a computer of yours",
        Origin::Carried => "came with a profile",
        Origin::Derived => "a card of the same generation",
        Origin::Test => "test data",
    };
    format!("{origin}: {} ({})", source.reference, source.collected_at)
}

/// The GPU's name; its device number too where the catalogue has several cards of that name.
fn gpu_title(catalog: &Catalog, gpu: &GpuSetRecord) -> String {
    let name = gpu_name(&gpu.unmasked_renderer);
    let Some((family, card)) = card_of(&catalog.gpu_cards, gpu) else {
        return name;
    };
    let same = family.cards.iter().filter(|each| each.name == card.name);
    let laptop = if card.class == "laptop" {
        ", laptop"
    } else {
        ""
    };
    if same.count() > 1 {
        format!("{name} ({}{laptop})", card.device_id)
    } else if laptop.is_empty() {
        name
    } else {
        format!("{name} (laptop)")
    }
}

fn gpus(catalog: &Catalog, params: &CatalogListParams) -> Vec<CatalogSet> {
    let fits = |g: &&GpuSetRecord| {
        let offered = ![Origin::Test, Origin::Carried].contains(&g.source.origin);
        params.os.is_none_or(|os| os == g.os) && offered
    };
    catalog
        .gpu_sets
        .iter()
        .filter(fits)
        .map(|gpu| {
            let backend = if gpu.backend == "metal" {
                "Metal"
            } else {
                "Direct3D 11"
            };
            CatalogSet {
                kind: CatalogKind::Gpu,
                set: CatalogRef {
                    set: gpu.id.clone(),
                    version: gpu.version,
                },
                os: gpu.os,
                title: format!("{}, {backend}", gpu_title(catalog, gpu)),
                provenance: provenance(&gpu.source),
            }
        })
        .collect()
}

fn fonts(catalog: &Catalog, params: &CatalogListParams) -> Vec<CatalogSet> {
    let fits = |f: &&lb_catalog::records::fonts::FontSetRecord| {
        params.os.is_none_or(|os| os == f.os) && !f.languages.is_empty()
    };
    catalog
        .font_sets
        .iter()
        .filter(fits)
        .map(|font| CatalogSet {
            kind: CatalogKind::Fonts,
            set: CatalogRef {
                set: font.id.clone(),
                version: font.version,
            },
            os: font.os,
            title: format!(
                "{} fonts ({})",
                font.id.0.split('/').next().unwrap_or_default(),
                font.languages.join(", ")
            ),
            provenance: provenance(&font.source),
        })
        .collect()
}

fn voices(catalog: &Catalog, params: &CatalogListParams) -> Vec<CatalogSet> {
    let fits = |v: &&lb_catalog::records::voices::VoiceSetRecord| {
        params.os.is_none_or(|os| os == v.os) && v.source.origin != Origin::Test
    };
    catalog
        .voice_sets
        .iter()
        .filter(fits)
        .map(|set| CatalogSet {
            kind: CatalogKind::Voices,
            set: CatalogRef {
                set: set.id.clone(),
                version: set.version,
            },
            os: set.os,
            title: format!(
                "{} ({} voices)",
                set.id.0.rsplit('/').next().unwrap_or_default(),
                set.voices.len()
            ),
            provenance: provenance(&set.source),
        })
        .collect()
}

fn handle(
    service: &Service,
    context: &CallContext,
    params: CatalogListParams,
) -> ApiResult<CatalogList> {
    let _ = context;
    let catalog = &*service.catalog.current();
    let wanted = |kind: CatalogKind| params.kind.is_none_or(|k| k == kind);
    let mut sets = Vec::new();
    if wanted(CatalogKind::Gpu) {
        sets.extend(gpus(catalog, &params));
    }
    if wanted(CatalogKind::Fonts) {
        sets.extend(fonts(catalog, &params));
    }
    if wanted(CatalogKind::Voices) {
        sets.extend(voices(catalog, &params));
    }
    if params.kind.is_some() {
        return Ok(CatalogList {
            sets,
            keyboards: Vec::new(),
            classes: Vec::new(),
        });
    }
    let keyboards = catalog.keyboards(params.os).into_iter();
    let host = lb_platform::host::recent_facts();
    Ok(CatalogList {
        sets,
        keyboards: keyboards
            .map(|name| KeyboardLayout(name.to_string()))
            .collect(),
        classes: lb_generator::classes(catalog, params.os.unwrap_or(host_os()), Some(&host)),
    })
}
