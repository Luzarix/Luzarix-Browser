package main

import (
	"fmt"
	"slices"
	"strings"
)

// comment writes text as `//` lines of at most 116 characters.
func comment(out *strings.Builder, indent, text string) {
	line := indent + "//"
	for _, word := range strings.Fields(text) {
		if len(line)+len(word) > 112 && line != indent+"//" {
			out.WriteString(line + "\n")
			line = indent + "//"
		}
		line += " " + word
	}
	if line != indent+"//" {
		out.WriteString(line + "\n")
	}
}

// field writes one member of a struct. An optional member is left out when it is zero (`omitzero`, so an empty list is
// still sent); it is a pointer when the zero value says something else than absence.
func field(out *strings.Builder, schema *apiSchema, name string, n *node, required, merged bool) {
	comment(out, "\t", n.Description)
	_, nullable := withoutNull(n)
	written, base := goType(schema, n), underlying(schema, n)
	reference := strings.HasPrefix(base, "[]") || strings.HasPrefix(base, "map[") || base == "any"
	set := len(n.Default) > 0 && !slices.Contains([]string{"false", "0", `""`, "null"}, string(n.Default))
	scalar := base == "bool" || strings.Contains(base, "int") || strings.HasPrefix(base, "float")
	pointer := !reference && (nullable || (!required && set && scalar) || (merged && base != "string"))
	if pointer {
		written = "*" + written
	}
	omit := ""
	if !required {
		omit = ",omitzero"
	}
	fmt.Fprintf(out, "\t%s %s `json:\"%s%s\"`\n", goName(name), written, name, omit)
}

func structure(out *strings.Builder, schema *apiSchema, name string, n *node) {
	fmt.Fprintf(out, "type %s struct {\n", name)
	for _, key := range n.Properties.keys {
		field(out, schema, key, n.Properties.nodes[key], slices.Contains(n.Required, key), false)
	}
	out.WriteString("}\n")
}

// definition renders the Go declarations of one definition of the schema.
func definition(schema *apiSchema, raw string) string {
	n, name := schema.Definitions[raw], goName(raw)
	var out strings.Builder
	switch {
	case n.Properties != nil:
		comment(&out, "", name+": "+n.Description)
		structure(&out, schema, name, n)
	case len(n.OneOf) > 0:
		union(&out, schema, name, n)
	default:
		comment(&out, "", name+": "+n.Description)
		fmt.Fprintf(&out, "type %s = %s\n", name, goType(schema, n))
	}
	return out.String()
}

// union renders `oneOf`: a string type with its constants; one struct of optional members for objects told apart by
// which member they have; else `any` with a struct for every object form.
func union(out *strings.Builder, schema *apiSchema, name string, n *node) {
	var words, objects []*node
	tagged := false
	for _, option := range n.OneOf {
		if option.Const != nil {
			words = append(words, option)
			continue
		}
		objects = append(objects, option)
		tagged = tagged || option.Properties.nodes["kind"] != nil
	}
	comment(out, "", name+": "+n.Description)
	switch {
	case len(objects) == 0:
		fmt.Fprintf(out, "type %s string\n\n// Values of %s.\nconst (\n", name, name)
		for _, word := range words {
			comment(out, "\t", word.Description)
			fmt.Fprintf(out, "\t%s%s %s = %q\n", name, goName(*word.Const), name, *word.Const)
		}
		out.WriteString(")\n")
	case len(words) == 0 && !tagged:
		fmt.Fprintf(out, "// Set exactly one member.\ntype %s struct {\n", name)
		for _, option := range objects {
			for _, key := range option.Properties.keys {
				member := *option.Properties.nodes[key]
				member.Description = option.Description
				field(out, schema, key, &member, false, true)
			}
		}
		out.WriteString("}\n")
	default:
		variants(out, schema, name, words, objects)
	}
}

func variants(out *strings.Builder, schema *apiSchema, name string, words, objects []*node) {
	fmt.Fprintf(out, "// It is one of the values or structs that follow.\ntype %s = any\n", name)
	for _, word := range words {
		out.WriteString("\n")
		comment(out, "", word.Description)
		fmt.Fprintf(out, "const %s%s = %q\n", name, goName(*word.Const), *word.Const)
	}
	for _, option := range objects {
		tag := option.Properties.keys[0]
		if kind := option.Properties.nodes["kind"]; kind != nil {
			tag = *kind.Const
		}
		out.WriteString("\n")
		comment(out, "", name+goName(tag)+" is a form of "+name+". "+option.Description)
		if option.Properties.nodes["kind"] != nil {
			fmt.Fprintf(out, "// Kind is %q.\n", tag)
		}
		structure(out, schema, name+goName(tag), option)
	}
}
