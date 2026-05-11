#include "llama.h"

extern "C" {
LLAMA_API struct llama_sampler * handy_llama_sampler_init_grammar(
    const struct llama_vocab * vocab,
    const char * grammar_str,
    const char * grammar_root
) {
    try {
        return llama_sampler_init_grammar(vocab, grammar_str, grammar_root);
    } catch (...) {
        return nullptr;
    }
}

LLAMA_API int32_t handy_llama_sampler_sample(
    struct llama_sampler * sampler,
    struct llama_context * ctx,
    int32_t idx,
    int32_t * had_exception
) {
    try {
        if (had_exception) {
            *had_exception = 0;
        }
        return llama_sampler_sample(sampler, ctx, idx);
    } catch (...) {
        if (had_exception) {
            *had_exception = 1;
        }
        return LLAMA_TOKEN_NULL;
    }
}
}
