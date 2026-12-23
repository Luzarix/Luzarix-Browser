//! `fingerprint.catalog.list`: the GPU, font and voice sets a profile can pin, the keyboards it can have.

use std::sync::Arc;

use lb_api::methods::fingerprint::catalog_list::{
    CatalogKind, CatalogList, CatalogListParams, CatalogSet, FingerprintCatalogList,
};
use lb_catalog::Catalog;
use lb_catalog::records::{Origin, Source};
use lb_profile_schema::CatalogRef;
use lb_profile_schema::device::keyboard::KeyboardLayout;
use lb_server::{CallContext, MethodTable};

use crate::errors::ApiResult;
use crate::fingerprint::catalog;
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
        Origin::Test => "test data",
    };
    format!("{origin}: {} ({})", source.reference, source.collected_at)
}

fn gpus(catalog: &Catalog, params: &CatalogListParams) -> Vec<CatalogSet> {
    let fits = |g: &&lb_catalog::records::gpu::GpuSetRecord| {
        params.os.is_none_or(|os| os == g.os) && g.source.origin != Origin::Test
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
                title: format!(
                    "{}, {backend}",
                    lb_catalog::collected::gpu_name(&gpu.unmasked_renderer)
                ),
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
    let _ = (service, context);
    let catalog = catalog()?;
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
    let keyboards = match params.kind {
        Some(_) => Vec::new(),
        None => catalog
            .keyboards(params.os)
            .into_iter()
            .map(|name| KeyboardLayout(name.to_string()))
            .collect(),
    };
    Ok(CatalogList { sets, keyboards })
}
