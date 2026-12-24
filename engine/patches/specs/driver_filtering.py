"""The anchored edits of `graphics/driver-filtering.patch` (ADR 0012): the samplers ANGLE (WebGL) and Dawn (canvas 2D and
the page through Skia, WebGPU) create are the ones the graphics driver of the host's profile makes of them. A driver
changes them inside CreateSamplerState() / CreateSampler(), below everything a page can ask, so the hooks stand at
these calls: one for all of ANGLE's Direct3D 11 samplers, one for each Direct3D backend of Dawn."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/graphics/driver-filtering.patch"

ANGLE = "third_party/angle/src/libANGLE/renderer/d3d/"
DAWN = "third_party/dawn/src/dawn/native/"
OURS = "luzarix/graphics/driver_sampler.h"
LABEL = '"//luzarix/graphics:driver_sampler"'

EDITS = {
    ANGLE + "BUILD.gn": [
        ('    public_deps = [ ":angle_d3d_shared" ]\n    public_configs = [ ":angle_d3d11_backend_config" ]\n',
         '    public_deps = [ ":angle_d3d_shared" ]\n'
         f"    deps = [ {LABEL} ]\n"
         '    public_configs = [ ":angle_d3d11_backend_config" ]\n'),
    ],
    ANGLE + "d3d11/ResourceManager11.cpp": [
        include_after("libANGLE/renderer/d3d/d3d11/ResourceManager11.h", OURS),
        ("    return device->CreateSamplerState(desc, resourceOut);\n",
         "    // Luzarix: as the graphics driver of the host's profile filters (ADR 0012).\n"
         "    const luzarix::core::SamplerFilter driver =\n"
         "        luzarix::graphics::DriverSampler(desc->Filter, desc->MaxAnisotropy);\n"
         "    D3D11_SAMPLER_DESC driverDesc = *desc;\n"
         "    driverDesc.Filter             = static_cast<D3D11_FILTER>(driver.filter);\n"
         "    driverDesc.MaxAnisotropy      = driver.max_anisotropy;\n"
         "    return device->CreateSamplerState(&driverDesc, resourceOut);\n"),
    ],
    DAWN + "BUILD.gn": [
        ('  if (dawn_enable_d3d11 || dawn_enable_d3d12) {\n    sources += [\n      "d3d/BackendD3D.cpp",\n',
         f"  if (dawn_enable_d3d11 || dawn_enable_d3d12) {{\n    deps += [ {LABEL} ]\n"
         '    sources += [\n      "d3d/BackendD3D.cpp",\n'),
    ],
    DAWN + "d3d11/SamplerD3D11.cpp": [
        include_after("src/dawn/native/d3d11/SamplerD3D11.h", OURS),
        ("            D3D11_ENCODE_BASIC_FILTER(minFilter, magFilter, mipmapFilter, reduction);\n    }\n",
         "            D3D11_ENCODE_BASIC_FILTER(minFilter, magFilter, mipmapFilter, reduction);\n    }\n"
         "    // Luzarix: as the graphics driver of the host's profile filters (ADR 0012).\n"
         "    const luzarix::core::SamplerFilter driver =\n"
         "        luzarix::graphics::DriverSampler(samplerDesc.Filter, samplerDesc.MaxAnisotropy);\n"
         "    samplerDesc.Filter = static_cast<D3D11_FILTER>(driver.filter);\n"
         "    samplerDesc.MaxAnisotropy = driver.max_anisotropy;\n"),
    ],
    DAWN + "d3d12/SamplerD3D12.cpp": [
        include_after("src/dawn/native/d3d12/SamplerD3D12.h", OURS),
        ("            D3D12_ENCODE_BASIC_FILTER(minFilter, magFilter, mipmapFilter, reduction);\n    }\n",
         "            D3D12_ENCODE_BASIC_FILTER(minFilter, magFilter, mipmapFilter, reduction);\n    }\n"
         "    // Luzarix: as the graphics driver of the host's profile filters (ADR 0012).\n"
         "    const luzarix::core::SamplerFilter driver =\n"
         "        luzarix::graphics::DriverSampler(mSamplerDesc.Filter, mSamplerDesc.MaxAnisotropy);\n"
         "    mSamplerDesc.Filter = static_cast<D3D12_FILTER>(driver.filter);\n"
         "    mSamplerDesc.MaxAnisotropy = driver.max_anisotropy;\n"),
    ],
}
