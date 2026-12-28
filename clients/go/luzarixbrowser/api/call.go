// Package api holds the params, results and event payloads of `lba/1` as Go types, generated from
// docs/reference/api.schema.json, and a typed name for every method:
//
//	info, err := api.Call(ctx, client, api.MethodProfilesGet, api.ProfileTarget{Profile: "Shop"})
package api

import "context"

// Method is the wire name of a method together with the types of its params and result.
type Method[P, R any] struct{ Name string }

// Caller sends a request and decodes its result; *luzarixbrowser.Client is one.
type Caller interface {
	Call(ctx context.Context, method string, params any, result any) error
}

// Call calls method with params and returns its result.
func Call[P, R any](ctx context.Context, caller Caller, method Method[P, R], params P) (R, error) {
	var result R
	err := caller.Call(ctx, method.Name, params, &result)
	return result, err
}
