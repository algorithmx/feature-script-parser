FeatureScript 3132;

/**
 * A small test fixture for const-wrapped operation field facts.
 * @param definition {{
 *      @field inferReferenceOptions {map} : {{
 *          @field partingLineSides {PartingLineSides} : @requiredif {`inferReferences` is `true`}
 *      }}
 * }}
 */
export const opDraft = function(context is Context, id is Id, definition is map)
{
    return @opDraft(context, id, definition);
};
