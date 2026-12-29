// Command generate writes the generated parts of the Go client from the API schema: luzarixbrowser/methods.go (a
// constant per method and per event of `lba/1`, so a misspelt name fails to compile) and the types of
// luzarixbrowser/api (params, results, event payloads and a typed name per method).
//
//	go run ./tools/generate [-check]
package main

import (
	"bytes"
	"encoding/json"
	"flag"
	"fmt"
	"go/format"
	"os"
	"path/filepath"
	"slices"
	"sort"
	"strings"
)

const schemaPath = "../../docs/reference/api.schema.json"
const targetPath = "luzarixbrowser/methods.go"
const apiFolder = "luzarixbrowser/api/"

func main() {
	check := flag.Bool("check", false, "only report whether the files equal what the schema gives")
	flag.Parse()
	raw, err := os.ReadFile(filepath.FromSlash(schemaPath))
	exit(err)
	var schema apiSchema
	exit(json.Unmarshal(raw, &schema))
	files, err := typeFiles(&schema)
	exit(err)
	files[targetPath], err = constants(&schema)
	exit(err)
	// api/call.go is written by hand; every other file there is generated.
	present, err := filepath.Glob(filepath.FromSlash(apiFolder + "*.go"))
	exit(err)
	stale := slices.DeleteFunc(present, func(path string) bool {
		name := filepath.ToSlash(path)
		_, generated := files[name]
		return generated || strings.HasSuffix(name, "/call.go") || strings.HasSuffix(name, "_test.go")
	})
	changed := []string{}
	for path, source := range files {
		current, _ := os.ReadFile(filepath.FromSlash(path))
		if !bytes.Equal(bytes.ReplaceAll(current, []byte("\r\n"), []byte("\n")), source) {
			changed = append(changed, path)
		}
	}
	slices.Sort(changed)
	if *check {
		for _, path := range append(changed, stale...) {
			fmt.Println(path, "differs from the schema (run the generator)")
		}
		if len(changed)+len(stale) > 0 {
			os.Exit(1)
		}
		fmt.Printf("%d generated files are up to date\n", len(files))
		return
	}
	for _, path := range stale {
		exit(os.Remove(path))
	}
	for _, path := range changed {
		exit(os.WriteFile(filepath.FromSlash(path), files[path], 0o644))
	}
	fmt.Printf("%d files written, %d removed\n", len(changed), len(stale))
}

func constants(schema *apiSchema) ([]byte, error) {
	var out bytes.Buffer
	fmt.Fprintf(&out, "%spackage luzarixbrowser\n\n", banner)
	fmt.Fprintf(&out, "// APIVersion is the version of lba/1 this library speaks.\nconst APIVersion = %q\n\n", schema.Version)
	write(&out, "Method", "the methods of lba/1", schema.Methods)
	write(&out, "Event", "the events of lba/1", schema.Events)
	return format.Source(out.Bytes())
}

func write(out *bytes.Buffer, prefix, what string, names map[string]entry) {
	sorted := make([]string, 0, len(names))
	for name := range names {
		sorted = append(sorted, name)
	}
	sort.Strings(sorted)
	fmt.Fprintf(out, "// %s\nconst (\n", what)
	for _, name := range sorted {
		fmt.Fprintf(out, "\t%s%s = %q\n", prefix, identifier(name), name)
	}
	fmt.Fprint(out, ")\n\n")
}

// identifier turns `profiles.start` into `ProfilesStart` and `page.created` into `PageCreated`.
func identifier(name string) string {
	var out strings.Builder
	for _, part := range strings.FieldsFunc(name, func(r rune) bool { return r == '.' || r == '_' }) {
		out.WriteString(strings.ToUpper(part[:1]) + part[1:])
	}
	return out.String()
}

func exit(err error) {
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}
