"""The anchored edits of `90-automation/inspector-reads.patch` (row 28): V8's inspector describes what a page logs
without running the page's code. In Chrome a DevTools client that listens to the console makes V8 call
`Error.prepareStackTrace` and getters a page planted, which tells the page that somebody listens."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))

PATCH = "luzarix/90-automation/inspector-reads.patch"

PEEK_STACK = '''
// static
MaybeDirectHandle<Object> ErrorUtils::PeekStack(Isolate* isolate,
                                                DirectHandle<JSObject> error) {
  // Luzarix: the text of GetFormattedStack() that calls no
  // Error.prepareStackTrace and is not kept: the page's own first read of the
  // stack still makes that call.
  ErrorUtils::StackPropertyLookupResult lookup =
      ErrorUtils::GetErrorStackProperty(isolate, error);
  Handle<FixedArray> frames;
  if (IsErrorStackData(*lookup.error_stack)) {
    auto data = Cast<ErrorStackData>(lookup.error_stack);
    if (data->HasFormattedStack()) {
      return direct_handle(data->formatted_stack(), isolate);
    }
    frames = handle(data->raw_data_for_call_site_infos(), isolate);
  } else if (IsFixedArray(*lookup.error_stack)) {
    frames = handle(Cast<FixedArray>(*lookup.error_stack), isolate);
  } else {
    return lookup.error_stack;
  }
  frames = CallSiteInfo::ExpandDeferredFrames(isolate, frames);
  IncrementalStringBuilder builder(isolate);
  builder.AppendString(Object::NoSideEffectsToString(isolate, error));
  const uint32_t count =
      frames->ulength().value() / CallSiteInfo::Fields::kCount;
  for (uint32_t i = 0; i < count; ++i) {
    builder.AppendCStringLiteral("\\n    at ");
    DirectHandle<CallSiteInfo> frame =
        CallSiteInfo::ConstructFromRawData(isolate, frames, i);
    v8::TryCatch try_catch(reinterpret_cast<v8::Isolate*>(isolate));
    SerializeCallSiteInfo(isolate, frame, &builder);
  }
  DirectHandle<String> text;
  if (!builder.Finish().ToHandle(&text)) {
    return {};
  }
  return text;
}
'''

PEEK_PROPERTY = '''
namespace {

// Luzarix: V8's own getter of an error's `stack`, whatever property holds it.
bool IsErrorStackGetter(i::Isolate* isolate, i::Tagged<i::Object> getter) {
  i::Tagged<i::Object> own =
      *isolate->factory()->error_stack_getter_fun_template();
  if (i::IsJSFunction(getter)) {
    i::Tagged<i::SharedFunctionInfo> shared =
        i::Cast<i::JSFunction>(getter)->shared();
    return shared->IsApiFunction() &&
           i::Tagged<i::Object>(shared->api_func_data()) == own;
  }
  return getter == own;
}

// Luzarix: a getter of the platform (the DOM), which calls no page code. A
// getter of the language may: RegExp's `flags` reads other properties.
bool IsPlatformGetter(i::Tagged<i::Object> getter) {
  return i::IsFunctionTemplateInfo(getter) ||
         (i::IsJSFunction(getter) &&
          i::Cast<i::JSFunction>(getter)->shared()->IsApiFunction());
}

}  // namespace

MaybeLocal<Value> PeekProperty(Local<Context> context, Local<Object> object,
                               Local<Value> key) {
  i::Isolate* isolate = i::Isolate::Current();
  i::DirectHandle<i::JSReceiver> receiver = Utils::OpenDirectHandle(*object);
  bool valid = false;
  i::PropertyKey lookup_key(isolate, Utils::OpenDirectHandle(*key), &valid);
  if (!valid) return {};
  i::LookupIterator it(isolate, receiver, lookup_key,
                       i::LookupIterator::PROTOTYPE_CHAIN_SKIP_INTERCEPTOR);
  while (it.state() == i::LookupIterator::ACCESS_CHECK && it.HasAccess()) {
    it.Next();
  }
  if (it.state() == i::LookupIterator::DATA) {
    i::DirectHandle<i::Object> value = it.GetDataValue();
    return Utils::ToLocal(value);
  }
  // Nothing there, or a proxy.
  if (it.state() != i::LookupIterator::ACCESSOR) return {};
  i::DirectHandle<i::Object> accessors = it.GetAccessors();
  if (i::IsAccessorPair(*accessors)) {
    i::Tagged<i::Object> getter =
        i::Cast<i::AccessorPair>(*accessors)->getter();
    if (IsErrorStackGetter(isolate, getter)) {
      i::DirectHandle<i::Object> stack;
      if (!i::IsJSObject(*receiver) ||
          !i::ErrorUtils::PeekStack(isolate, i::Cast<i::JSObject>(receiver))
               .ToHandle(&stack)) {
        return {};
      }
      return Utils::ToLocal(stack);
    }
    if (!IsPlatformGetter(getter)) return {};
  }
  return object->Get(context, key);
}
'''

MIRROR = "v8::debug::PeekProperty(context, object, "

EDITS = {
    "v8/src/execution/messages.h": [
        ("  static MaybeDirectHandle<Object> GetFormattedStack(\n"
         "      Isolate* isolate, DirectHandle<JSObject> maybe_error_object);\n",
         "  static MaybeDirectHandle<Object> GetFormattedStack(\n"
         "      Isolate* isolate, DirectHandle<JSObject> maybe_error_object);\n"
         "  // Luzarix: the same text for a DevTools client: runs no page code and\n"
         "  // leaves the error as it is.\n"
         "  static MaybeDirectHandle<Object> PeekStack(Isolate* isolate,\n"
         "                                             DirectHandle<JSObject> error);\n"),
    ],
    "v8/src/execution/messages.cc": [
        ("\n// static\nvoid ErrorUtils::SetFormattedStack(",
         PEEK_STACK + "\n// static\nvoid ErrorUtils::SetFormattedStack("),
    ],
    "v8/src/debug/debug-interface.h": [
        ("V8_EXPORT_PRIVATE bool IsBuiltinOrApiFunction(v8::Local<v8::Value> value);\n",
         "V8_EXPORT_PRIVATE bool IsBuiltinOrApiFunction(v8::Local<v8::Value> value);\n"
         "\n"
         "// Luzarix: the value of a property (a name or an index) as far as it can be\n"
         "// read without running the page's code: data, attributes of the platform and an\n"
         "// error's stack. Empty for the rest.\n"
         "V8_EXPORT_PRIVATE v8::MaybeLocal<v8::Value> PeekProperty(\n"
         "    v8::Local<v8::Context> context, v8::Local<v8::Object> object,\n"
         "    v8::Local<v8::Value> key);\n"),
    ],
    "v8/src/debug/debug-interface.cc": [
        ('#include "src/execution/vm-state-inl.h"\n',
         '#include "src/execution/messages.h"  // Luzarix\n'
         '#include "src/execution/vm-state-inl.h"\n'),
        ('#include "src/objects/js-generator-inl.h"\n',
         '#include "src/objects/js-generator-inl.h"\n'
         '#include "src/objects/lookup-inl.h"  // Luzarix\n'),
        ("\nvoid GlobalLexicalScopeNames(v8::Local<v8::Context> v8_context,\n",
         PEEK_PROPERTY + "\nvoid GlobalLexicalScopeNames(v8::Local<v8::Context> v8_context,\n"),
    ],
    "v8/src/inspector/value-mirror.cc": [
        ("  if (!descriptor->IsObject()) return object->Get(context, name);\n",
         "  // Luzarix: here and below, nothing of the page runs for a DevTools client.\n"
         f"  if (!descriptor->IsObject()) {{\n    return {MIRROR}name);\n  }}\n"),
        ("  if (!hasGet.FromJust()) {\n    return object->Get(context, name);\n",
         f"  if (!hasGet.FromJust()) {{\n    return {MIRROR}name);\n"),
        ("    return v8::MaybeLocal<v8::Value>();\n  }\n\n  return object->Get(context, name);\n",
         f"    return v8::MaybeLocal<v8::Value>();\n  }}\n\n  return {MIRROR}name);\n"),
        ("            if (object->Get(context, v8Name).ToLocal(&value)) {\n",
         f"            if ({MIRROR}v8Name)\n                    .ToLocal(&value)) {{\n"),
        ('    if (value->Get(context, toV8String(isolate, "length"))\n            .ToLocal(&lengthValue)) {\n',
         "    if (v8::debug::PeekProperty(context, value,\n"
         '                                toV8String(isolate, "length"))\n'
         "            .ToLocal(&lengthValue)) {\n"),
    ],
    "v8/src/inspector/injected-script.cc": [
        ("      if (v8Columns->Get(context, i).ToLocal(&column) && column->IsString()) {\n",
         "      // Luzarix: runs no getter of the page.\n"
         "      if (v8::debug::PeekProperty(context, v8Columns,\n"
         "                                  v8::Integer::NewFromUnsigned(isolate, i))\n"
         "              .ToLocal(&column) &&\n"
         "          column->IsString()) {\n"),
    ],
}
