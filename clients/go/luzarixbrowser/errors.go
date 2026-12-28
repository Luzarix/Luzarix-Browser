package luzarixbrowser

import (
	"errors"
	"fmt"
)

// Kind is the machine-readable kind of an API error (docs/reference/api.md "Errors"). Callers branch on it, never on
// the message.
type Kind string

// The kinds of lba/1.
const (
	KindParseError        Kind = "parse_error"
	KindInvalidRequest    Kind = "invalid_request"
	KindMethodNotFound    Kind = "method_not_found"
	KindInvalidParams     Kind = "invalid_params"
	KindInternalError     Kind = "internal_error"
	KindInvalidState      Kind = "invalid_state"
	KindNotSupported      Kind = "not_supported"
	KindBusy              Kind = "busy"
	KindNotFound          Kind = "not_found"
	KindEngineUnavailable Kind = "engine_unavailable"
	KindTimeout           Kind = "timeout"
	KindResource          Kind = "resource"
	KindIncompatible      Kind = "incompatible"
	KindConflict          Kind = "conflict"
	KindForceRequired     Kind = "force_required"
	KindProxyFailed       Kind = "proxy_failed"
	KindValidationFailed  Kind = "validation_failed"
	KindTransferRejected  Kind = "transfer_rejected"
	KindNavigationFailed  Kind = "navigation_failed"
	KindNotActionable     Kind = "not_actionable"
	KindUnauthorized      Kind = "unauthorized"
)

// APIError is an error answer of the service: {code, message, data: {kind, retryable, detail?}}.
type APIError struct {
	Code      int
	Message   string
	Kind      Kind
	Retryable bool
	Detail    string
}

func (e *APIError) Error() string {
	if e.Detail != "" {
		return fmt.Sprintf("%s: %s (%s)", e.Kind, e.Message, e.Detail)
	}
	return fmt.Sprintf("%s: %s", e.Kind, e.Message)
}

// Is makes `errors.Is(err, &APIError{Kind: KindNotFound})` match every error of that kind.
func (e *APIError) Is(target error) bool {
	other, ok := target.(*APIError)
	return ok && other.Kind != "" && other.Kind == e.Kind
}

// Sentinels for errors.Is.
var (
	ErrClosed             = errors.New("luzarixbrowser: the connection is closed")
	ErrServiceUnavailable = errors.New("luzarixbrowser: no service answers and none could be started")
)

// KindOf is the kind of an API error in err's chain, or "" when err is none.
func KindOf(err error) Kind {
	var api *APIError
	if errors.As(err, &api) {
		return api.Kind
	}
	return ""
}

// IsKind reports whether err is an API error of the given kind.
func IsKind(err error, kind Kind) bool { return KindOf(err) == kind }

// apiErrorFrom reads the `error` member of a response.
func apiErrorFrom(raw *rawError) *APIError {
	kind := Kind(raw.Data.Kind)
	if kind == "" {
		kind = KindInternalError
	}
	return &APIError{Code: raw.Code, Message: raw.Message, Kind: kind, Retryable: raw.Data.Retryable,
		Detail: raw.Data.Detail}
}

type rawError struct {
	Code    int    `json:"code"`
	Message string `json:"message"`
	Data    struct {
		Kind      string `json:"kind"`
		Retryable bool   `json:"retryable"`
		Detail    string `json:"detail"`
	} `json:"data"`
}
