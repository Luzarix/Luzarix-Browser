package main

import (
	"bytes"
	"encoding/json"
	"slices"
	"strings"
)

// node is a JSON Schema node; the members keep the order of the file.
type node struct {
	Ref         string          `json:"$ref"`
	Type        json.RawMessage `json:"type"`
	Format      string          `json:"format"`
	Description string          `json:"description"`
	Const       *string         `json:"const"`
	Default     json.RawMessage `json:"default"`
	Properties  *object         `json:"properties"`
	Required    []string        `json:"required"`
	Items       *node           `json:"items"`
	AnyOf       []*node         `json:"anyOf"`
	OneOf       []*node         `json:"oneOf"`
	Additional  json.RawMessage `json:"additionalProperties"`
	Patterns    *object         `json:"patternProperties"`
}

// object is an ordered map of schema nodes.
type object struct {
	keys  []string
	nodes map[string]*node
}

func (o *object) UnmarshalJSON(data []byte) error {
	o.nodes = map[string]*node{}
	if err := json.Unmarshal(data, &o.nodes); err != nil {
		return err
	}
	decoder := json.NewDecoder(bytes.NewReader(data))
	if _, err := decoder.Token(); err != nil {
		return err
	}
	for decoder.More() {
		key, err := decoder.Token()
		if err != nil {
			return err
		}
		o.keys = append(o.keys, key.(string))
		var skipped json.RawMessage
		if err := decoder.Decode(&skipped); err != nil {
			return err
		}
	}
	return nil
}

type entry struct {
	Params *node `json:"params"`
	Result *node `json:"result"`
}

type apiSchema struct {
	Version     string           `json:"x-lba-version"`
	Definitions map[string]*node `json:"$defs"`
	Methods     map[string]entry `json:"x-lba-methods"`
	Events      map[string]entry `json:"x-lba-events"`
}

func refName(ref string) string { return ref[strings.LastIndex(ref, "/")+1:] }

// references lists the definitions n names.
func references(n *node) []string {
	if n == nil {
		return nil
	}
	var out []string
	if n.Ref != "" {
		out = append(out, refName(n.Ref))
	}
	children := slices.Concat([]*node{n.Items}, n.AnyOf, n.OneOf)
	for _, members := range []*object{n.Properties, n.Patterns} {
		if members != nil {
			for _, key := range members.keys {
				children = append(children, members.nodes[key])
			}
		}
	}
	if values := n.values(); values != nil {
		children = append(children, values)
	}
	for _, child := range children {
		out = append(out, references(child)...)
	}
	return out
}

// values is the schema of a map's values, nil when n is no map.
func (n *node) values() *node {
	if n.Patterns != nil && len(n.Patterns.keys) > 0 {
		return n.Patterns.nodes[n.Patterns.keys[0]]
	}
	var values node
	if len(n.Additional) > 0 && n.Additional[0] == '{' && json.Unmarshal(n.Additional, &values) == nil {
		return &values
	}
	return nil
}

// UnmarshalJSON reads a schema node; the schema `true` (any value) is the empty node.
func (n *node) UnmarshalJSON(data []byte) error {
	if string(data) == "true" || string(data) == "false" {
		return nil
	}
	type plain node
	return json.Unmarshal(data, (*plain)(n))
}
