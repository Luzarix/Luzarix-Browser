package main

import (
	"encoding/json"
	"slices"
	"strings"
)

// initialisms are written in capitals in Go names.
var initialisms = map[string]string{"api": "API", "cdp": "CDP", "cpu": "CPU", "css": "CSS", "dpr": "DPR", "gpu": "GPU",
	"id": "ID", "ids": "IDs", "ip": "IP", "os": "OS", "pdf": "PDF", "tls": "TLS", "udp": "UDP", "url": "URL",
	"xpath": "XPath"}

// goName turns `set_headers`, `no-preference`, `AutoOr_LanguageList` or `lbp/1` into an exported Go name.
func goName(name string) string {
	var out strings.Builder
	for _, part := range strings.FieldsFunc(name, func(r rune) bool { return strings.ContainsRune("._-/ ", r) }) {
		if written, ok := initialisms[part]; ok {
			out.WriteString(written)
			continue
		}
		out.WriteString(strings.ToUpper(part[:1]) + part[1:])
	}
	return out.String()
}

// kinds returns the node's JSON types without "null", and whether "null" is among them.
func (n *node) kinds() (string, bool) {
	var one string
	if json.Unmarshal(n.Type, &one) == nil {
		return one, false
	}
	var several []string
	_ = json.Unmarshal(n.Type, &several)
	nullable := slices.Contains(several, "null")
	several = slices.DeleteFunc(several, func(kind string) bool { return kind == "null" })
	if len(several) != 1 {
		return "", nullable
	}
	return several[0], nullable
}

// withoutNull unwraps `anyOf: [X, null]`.
func withoutNull(n *node) (*node, bool) {
	if len(n.AnyOf) == 2 {
		if kind, _ := n.AnyOf[1].kinds(); kind == "null" {
			return n.AnyOf[0], true
		}
	}
	_, nullable := n.kinds()
	return n, nullable
}

// isString tells whether every value of n is a JSON string.
func isString(schema *apiSchema, n *node) bool {
	if n.Ref != "" {
		return isString(schema, schema.Definitions[refName(n.Ref)])
	}
	if choices := append(append([]*node{}, n.AnyOf...), n.OneOf...); len(choices) > 0 {
		return !slices.ContainsFunc(choices, func(choice *node) bool { return !isString(schema, choice) })
	}
	kind, _ := n.kinds()
	return kind == "string"
}

// goType is the Go type of a value of n.
func goType(schema *apiSchema, n *node) string {
	n, _ = withoutNull(n)
	if n.Ref != "" {
		return goName(refName(n.Ref))
	}
	if len(n.AnyOf) > 0 {
		if isString(schema, n) {
			return "string"
		}
		return "any"
	}
	switch kind, _ := n.kinds(); kind {
	case "string":
		return "string"
	case "boolean":
		return "bool"
	case "number":
		return "float64"
	case "integer":
		if strings.HasPrefix(n.Format, "int") || strings.HasPrefix(n.Format, "uint") {
			return n.Format
		}
		return "int64"
	case "array":
		return "[]" + goType(schema, n.Items)
	case "object":
		if values := n.values(); values != nil {
			return "map[string]" + goType(schema, values)
		}
		return "map[string]any"
	}
	return "any"
}

// underlying is goType with aliases of the schema followed to the type they stand for.
func underlying(schema *apiSchema, n *node) string {
	n, _ = withoutNull(n)
	if n.Ref != "" {
		target := schema.Definitions[refName(n.Ref)]
		if target.Properties != nil || len(target.OneOf) > 0 {
			return goType(schema, n)
		}
		return underlying(schema, target)
	}
	return goType(schema, n)
}
