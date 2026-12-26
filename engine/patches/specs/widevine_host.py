"""The anchored edits of `media/widevine-host.patch` (row 17): the files of this program Chrome names to the Widevine
module. Google's builds let the module look at the program that runs it (`enable_cdm_host_verification`); without that
call the module writes a whole licence request, with its client identification readable, as the first message of a
session, where Chrome's first message asks for the server's certificate — any page sees the difference. The files are
the engine's own and unsigned: a licence server learns the truth, as it does of a Chrome without its signature files."""

PATCH = "luzarix/20-fingerprint/media/widevine-host.patch"

EDITS = {
    "chrome/common/media/cdm_host_file_path.cc": [
        ('#endif\n'
         '\n'
         '#if BUILDFLAG(GOOGLE_CHROME_BRANDING)\n',
         '#endif\n'
         '\n'
         "// Luzarix: this program's own files, unsigned (row 17).\n"
         '#if BUILDFLAG(GOOGLE_CHROME_BRANDING) || BUILDFLAG(IS_WIN)\n'),
        ('#else  // BUILDFLAG(GOOGLE_CHROME_BRANDING)\n',
         '#else  // BUILDFLAG(GOOGLE_CHROME_BRANDING) || BUILDFLAG(IS_WIN)\n'),
        ('#endif  // BUILDFLAG(GOOGLE_CHROME_BRANDING)\n',
         '#endif  // BUILDFLAG(GOOGLE_CHROME_BRANDING) || BUILDFLAG(IS_WIN)\n'),
    ],
}
