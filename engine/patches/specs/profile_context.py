"""The anchored edits of `10-profile/profile-context.patch`: a profile folder that `contexts.open` names lives outside
the host's own user data folder, is a profile Chrome knows and its last used one, keeps its session cookies by the context's choice and
encrypts its cookies with its own data key."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/10-profile/profile-context.patch"

EDITS = {
    "chrome/browser/profiles/profile_manager.cc": [
        include_after("chrome/browser/profiles/profile_manager.h", "luzarix/browser/profile/profile_context_options.h"),
        ("bool ProfileManager::IsAllowedProfilePath(const base::FilePath& path) const {\n"
         "  return path.DirName() == user_data_dir() && !path.EndsWithSeparator() &&\n"
         "         profiles::IsValidProfileDirectoryName(path.BaseName());\n",
         "bool ProfileManager::IsAllowedProfilePath(const base::FilePath& path) const {\n"
         "  // Luzarix: a profile folder that lbc/1 `contexts.open` registered.\n"
         "  if (luzarix::profile::IsAllowedExternalProfilePath(path)) {\n"
         "    return true;\n"
         "  }\n"
         "  return path.DirName() == user_data_dir() && !path.EndsWithSeparator() &&\n"
         "         profiles::IsValidProfileDirectoryName(path.BaseName());\n"),
        ("base::FilePath ProfileManager::GetLastUsedProfileDir() {\n",
         "base::FilePath ProfileManager::GetLastUsedProfileDir() {\n"
         "  // Luzarix: the open context, so that nothing starts an empty profile.\n"
         "  if (const std::optional<base::FilePath> opened =\n"
         "          luzarix::profile::OpenedProfilePath()) {\n"
         "    return *opened;\n"
         "  }\n"),
        ("  TRACE_EVENT0(\"browser\", \"ProfileManager::AddProfileToCache\");\n"
         "  if (profile->IsGuestSession() || profile->IsSystemProfile())\n"
         "    return;\n",
         "  TRACE_EVENT0(\"browser\", \"ProfileManager::AddProfileToCache\");\n"
         "  if (profile->IsGuestSession() || profile->IsSystemProfile())\n"
         "    return;\n"
         "  // Luzarix: the start profile of a host the service controls is nobody's.\n"
         "  if (!luzarix::profile::IsInUse(profile->GetPath())) {\n"
         "    return;\n"
         "  }\n"),
    ],
    # Chrome's register of profiles, which its menus, sign-ins and pages expect every profile in.
    "chrome/browser/profiles/profile_attributes_storage.cc": [
        ("    const base::FilePath& profile_path) const {\n"
         "  // TODO(crbug.com/591015591): CHECK-exclusion: Convert to a CHECK once we are\n",
         "    const base::FilePath& profile_path) const {\n"
         "  // Luzarix: a profile elsewhere (lbc/1 `contexts.open`) has its whole path\n"
         "  // for a key.\n"
         "  if (profile_path.IsAbsolute() && profile_path.DirName() != user_data_dir_) {\n"
         "    return profile_path.AsUTF8Unsafe();\n"
         "  }\n"
         "  // TODO(crbug.com/591015591): CHECK-exclusion: Convert to a CHECK once we are\n"),
        ("  base::FilePath path =\n"
         "      user_data_dir_.Append(base::FilePath::FromUTF8Unsafe(key));\n",
         "  // Luzarix: see StorageKeyFromProfilePath().\n"
         "  base::FilePath path = base::FilePath::FromUTF8Unsafe(key);\n"
         "  if (!path.IsAbsolute()) {\n"
         "    path = user_data_dir_.Append(path);\n"
         "  }\n"),
    ],
    "chrome/browser/profiles/profile_impl.cc": [
        include_after("chrome/browser/profiles/profile_impl.h", "luzarix/browser/profile/profile_context_options.h"),
        ("bool ProfileImpl::ShouldRestoreOldSessionCookies() {\n",
         "bool ProfileImpl::ShouldRestoreOldSessionCookies() {\n"
         "  // Luzarix: the context's `restore_session` (lbc/1), known before the\n"
         "  // profile's network context exists.\n"
         "  if (const std::optional<bool> restore =\n"
         "          luzarix::profile::RestoreSessionFor(GetPath())) {\n"
         "    return *restore;\n"
         "  }\n"),
    ],
    "chrome/browser/net/profile_network_context_service.cc": [
        include_after("chrome/browser/net/profile_network_context_service.h",
                      "luzarix/browser/profile/data_key_provider.h"),
        ("      ->ConfigureDefaultNetworkContextParams(network_context_params);\n",
         "      ->ConfigureDefaultNetworkContextParams(network_context_params);\n"
         "  // Luzarix: the profile's cookies are encrypted with its own data key.\n"
         "  if (auto cookie_encryption =\n"
         "          luzarix::profile::BindProfileCookieEncryption(profile_->GetPath());\n"
         "      cookie_encryption.is_valid()) {\n"
         "    network_context_params->cookie_encryption_provider =\n"
         "        std::move(cookie_encryption);\n"
         "  }\n"),
    ],
    "chrome/browser/profiles/BUILD.gn": [
        ('  public_deps = [ ":profiles" ]\n\n  deps = [\n    ":profile",\n',
         '  public_deps = [ ":profiles" ]\n\n  deps = [\n    "//luzarix/browser/profile",\n    ":profile",\n'),
        ('source_set("profile_manager_impl") {\n  sources = [\n',
         'source_set("profile_manager_impl") {\n  # Luzarix: profile folders registered over lbc/1.\n'
         '  public_deps = [ "//luzarix/browser/profile" ]\n\n  sources = [\n'),
    ],
}
