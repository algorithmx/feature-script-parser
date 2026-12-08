FeatureScript 3132;
import(path : "onshape/std/common.fs", version : "3132.0");

// CHECK 01: is the `name` field of setAttribute / getAttributes optional?
// WHY: the std-library copy calls setAttribute without "name" 54x and getAttributes 14x; the linter (doc index) reports
//      missing-definition-field (info) for each = noise if optional. Earlier Onshape run was inconclusive (failed on `entities` first).
//      The std doc comment of getAttributes itself describes "Legacy unnamed attributes" (pattern given, `name` omitted), so `name` is probably optional, at
//      least for typed (custom-type) attribute values. This check pins down exactly what Onshape accepts.
// LINTER (baseline): info missing-definition-field "`setAttribute` requires field `name`".
// OBSERVE: editor markers (expect none); Part Studio feature "ZZ chk01" regenerates without error; console lines PROBE 01.*
// PASS CRITERIA: PROBE 01.setPlain / 01.setTyped not THROWS and 01.getTyped finds 1 attribute => `name` optional -> drop the rule or make it conditional
//                (e.g. only warn when `attribute` is a plain map). Record which of the four forms throw and the exact text.
// LINTER: clean: no `missing-definition-field` for `name`.
// DECISION: the `name` of `setAttribute` and `getAttributes` is optional, typed and plain alike
//           (crates/fs-analysis/data/onshape_facts.json, `optional_fields`).

function probe(label is string, f)
{
    try
    {
        const v = f();
        var text = try silent ("" ~ v);
        println("PROBE " ~ label ~ " => " ~ (text == undefined ? "<undefined or not printable>" : text));
    }
    catch (e)
    {
        println("PROBE " ~ label ~ " => THROWS");
        println(e);
    }
}

export type ChkAttr typecheck canBeChkAttr;
export predicate canBeChkAttr(v) { v is map; v.chk is number; }

annotation { "Feature Type Name" : "ZZ chk01" }
export const chk01 = defineFeature(function(context is Context, id is Id, definition is map)
    precondition
    {
    }
    {
        fCuboid(context, id + "box", { "corner1" : vector(0, 0, 0) * inch, "corner2" : vector(1, 1, 1) * inch });
        const body = qCreatedBy(id + "box", EntityType.BODY);
        probe("01.setPlain (no name)", function() { setAttribute(context, { "entities" : body, "attribute" : { "chk" : 1 } }); return "ok"; });
        probe("01.setTyped (no name)", function() { setAttribute(context, { "entities" : body, "attribute" : { "chk" : 1 } as ChkAttr }); return "ok"; });
        probe("01.getTyped (pattern, no name)", function() { return size(getAttributes(context, { "entities" : body, "attributePattern" : { "chk" : 1 } as ChkAttr })); });
        probe("01.getPlain (pattern, no name)", function() { return size(getAttributes(context, { "entities" : body, "attributePattern" : { "chk" : 1 } })); });
        probe("01.setNamed (control)", function() { setAttribute(context, { "entities" : body, "name" : "named", "attribute" : { "chk" : 2 } }); return "ok"; });
        probe("01.getNamed (control)", function() { return size(getAttributes(context, { "entities" : body, "name" : "named" })); });
    });
