package main

import (
	"slices"
	"strings"
)

// Event prefixes that belong to the group of the methods.
var groupOfPrefix = map[string]string{"profile": "profiles", "page": "pages", "download": "downloads",
	"dialog": "dialogs", "engine": "engines", "proxy": "proxies"}

const common = "common"

type group struct {
	name string
	// members are ordered so that a definition follows what it refers to.
	members []string
}

// users tells, for every definition that params, results and event payloads reach, the groups that reach it.
func users(schema *apiSchema) map[string]map[string]bool {
	out := map[string]map[string]bool{}
	for _, table := range []map[string]entry{schema.Methods, schema.Events} {
		for method, entry := range table {
			prefix, _, _ := strings.Cut(method, ".")
			name := prefix
			if merged, ok := groupOfPrefix[prefix]; ok {
				name = merged
			}
			waiting := append(references(entry.Params), references(entry.Result)...)
			for len(waiting) > 0 {
				definition := waiting[len(waiting)-1]
				waiting = waiting[:len(waiting)-1]
				if out[definition] == nil {
					out[definition] = map[string]bool{}
				}
				if !out[definition][name] {
					out[definition][name] = true
					waiting = append(waiting, references(schema.Definitions[definition])...)
				}
			}
		}
	}
	return out
}

// grouped puts each definition into the group that alone uses it (`common` when several do), `common` first.
func grouped(schema *apiSchema) []group {
	members := map[string][]string{}
	for definition, by := range users(schema) {
		name := common
		if len(by) == 1 {
			for only := range by {
				name = only
			}
		}
		members[name] = append(members[name], definition)
	}
	var out []group
	for name, names := range members {
		slices.Sort(names)
		out = append(out, group{name, ordered(schema, names)})
	}
	slices.SortFunc(out, func(a, b group) int {
		if (a.name == common) != (b.name == common) {
			if a.name == common {
				return -1
			}
			return 1
		}
		return strings.Compare(a.name, b.name)
	})
	return out
}

func ordered(schema *apiSchema, names []string) []string {
	var out []string
	seen := map[string]bool{}
	var visit func(string)
	visit = func(name string) {
		if seen[name] || !slices.Contains(names, name) {
			return
		}
		seen[name] = true
		for _, other := range references(schema.Definitions[name]) {
			visit(other)
		}
		out = append(out, name)
	}
	for _, name := range names {
		visit(name)
	}
	return out
}
