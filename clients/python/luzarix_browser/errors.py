"""Errors of the client: one class per error kind of `lba/1` (docs/reference/api.md "Errors"), so callers branch on the class
(`except NotFound`) or on `error.kind`, never on the message."""

from __future__ import annotations


class LuzarixError(Exception):
    """Base of every error of this library."""


class ConnectionClosed(LuzarixError):
    """The connection to the service ended (the service stopped, or `close()` was called)."""


class ServiceUnavailable(LuzarixError):
    """No service answers at the endpoint and none could be started."""


class ApiError(LuzarixError):
    """The service answered with an error object: `{code, message, data: {kind, retryable, detail?}}`."""

    kind = "internal_error"

    def __init__(self, code: int, message: str, retryable: bool = False, detail=None, kind: str | None = None):
        super().__init__(f"{kind or self.kind}: {message}" + (f" ({detail})" if detail else ""))
        self.code = code
        self.message = message
        self.retryable = retryable
        self.detail = detail
        if kind:
            self.kind = kind


def _declare(name: str, kind: str, summary: str) -> type[ApiError]:
    return type(name, (ApiError,), {"kind": kind, "__doc__": summary, "__module__": __name__})


# kind -> (class name, meaning); the table of docs/reference/api.md.
_KINDS = {
    "parse_error": ("ParseError", "The message is not valid JSON."),
    "invalid_request": ("InvalidRequest", "Not a valid request, or the first request is not `session.hello`."),
    "method_not_found": ("MethodNotFound", "No such method."),
    "invalid_params": ("InvalidParams", "Params do not match the method's schema or break a rule outside it."),
    "internal_error": ("InternalError", "A fault of the service; its log has the details."),
    "invalid_state": ("InvalidState", "The profile's state does not allow it."),
    "not_supported": ("NotSupported", "This service, engine or computer cannot do it (yet)."),
    "busy": ("Busy", "Another operation holds the profile; the same request may succeed later."),
    "not_found": ("NotFound", "No such profile, page, element, proxy, engine, download or contact."),
    "engine_unavailable": ("EngineUnavailable", "No engine can run the profile, or the engine stopped answering."),
    "timeout": ("Timeout", "The operation did not finish in time."),
    "resource": ("ResourceExhausted", "Not enough disk space, memory or handles."),
    "incompatible": ("Incompatible", "API versions do not match, or the engine is older than the profile has used."),
    "conflict": ("Conflict", "A name is taken, a revision is stale, or the object is in use."),
    "force_required": ("ForceRequired", "The profile was created by another client: repeat with `force`."),
    "proxy_failed": ("ProxyFailed", "The proxy cannot be reached or refused."),
    "validation_failed": ("ValidationFailed", "The validator found errors: repeat with `confirm_errors`."),
    "transfer_rejected": ("TransferRejected", "A transfer file failed its checks."),
    "navigation_failed": ("NavigationFailed", "The page could not be loaded."),
    "not_actionable": ("NotActionable", "The element is hidden, covered, disabled or detached."),
    "unauthorized": ("Unauthorized", "Remote access without a valid token."),
}

BY_KIND: dict[str, type[ApiError]] = {}
for _kind, (_name, _summary) in _KINDS.items():
    BY_KIND[_kind] = globals()[_name] = _declare(_name, _kind, _summary)

__all__ = ["LuzarixError", "ConnectionClosed", "ServiceUnavailable", "ApiError", "BY_KIND",
           *(name for name, _ in _KINDS.values())]


def from_error_object(error: dict) -> ApiError:
    """The typed exception for an `error` member of a response."""
    data = error.get("data") or {}
    kind = data.get("kind", "internal_error")
    cls = BY_KIND.get(kind, ApiError)
    return cls(error.get("code", -32603), error.get("message", ""), bool(data.get("retryable", False)),
               data.get("detail"), kind=kind)
