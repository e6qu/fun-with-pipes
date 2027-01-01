/* The workloads of runtime_peer.fwp, with the same results. */
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static _Noreturn void fail(const char *message) { fprintf(stderr, "%s\n", message); exit(1); }

static void *allocate(size_t bytes) {
    void *memory = malloc(bytes ? bytes : 1);
    if (!memory) fail("out of memory");
    return memory;
}

static uint64_t mix(uint64_t check, uint64_t x) { return (check ^ x) * 0x100000001b3; }

static uint64_t scatter(uint64_t k) {
    uint64_t x = k * 0x9e3779b97f4a7c15;
    return x ^ (x >> 32);
}

/* ------------------------------------------------------------ Search tree */

typedef struct tree { struct tree *left, *right; uint64_t at; } tree;

static void insert(tree **place, uint64_t key) {
    while (*place) place = key < (*place)->at ? &(*place)->left : &(*place)->right;
    tree *node = allocate(sizeof *node);
    *node = (tree){0, 0, key};
    *place = node;
}

static void raise_all(tree *node) {
    if (!node) return;
    raise_all(node->left);
    node->at++;
    raise_all(node->right);
}

static uint64_t visit(const tree *node, uint64_t check) {
    if (!node) return check;
    return visit(node->right, mix(visit(node->left, check), node->at));
}

static void release(tree *node) {
    if (!node) return;
    release(node->left);
    release(node->right);
    free(node);
}

static uint64_t tree_step(uint64_t size, uint64_t i, uint64_t check) {
    tree *found = 0;
    for (uint64_t k = i; k < i + size; k++) insert(&found, scatter(k));
    raise_all(found);
    check = visit(found, check);
    release(found);
    return check;
}

/* ------------------------------------------------------------ Text */

typedef struct { char *data; size_t size, capacity; } text;

static void append(text *t, const char *data, size_t size) {
    if (size > t->capacity - t->size) {
        size_t capacity = t->capacity ? t->capacity : 64;
        while (size > capacity - t->size) {
            if (capacity > SIZE_MAX / 2) fail("text too long");
            capacity *= 2;
        }
        char *grown = realloc(t->data, capacity);
        if (!grown) fail("out of memory");
        t->data = grown;
        t->capacity = capacity;
    }
    memcpy(t->data + t->size, data, size);
    t->size += size;
}

static uint64_t sample(const char *data, size_t size, uint64_t check) {
    check = mix(check, size);
    for (size_t k = 0; k < 16; k++) {
        size_t place = k * size / 16;
        check = mix(check, place < size ? (unsigned char)data[place] : 0);
    }
    return check;
}

static uint64_t text_step(uint64_t size, uint64_t i, uint64_t check) {
    text t = {0, 0, 0};
    for (uint64_t k = 0; k < size; k++) {
        char line[48];
        int length = snprintf(line, sizeof line, "%s%" PRIu64 ",%" PRIu64, k ? "\n" : "", i + k, k * 3);
        append(&t, line, (size_t)length);
    }
    check = sample(t.data, t.size, check);
    free(t.data);
    return check;
}

/* ------------------------------------------------------------ JSON */

/* Numbers keep their text, and objects the order of their fields. Strings have
 * no escapes here; one would be an error. */
typedef enum { JSON_NULL, JSON_FALSE, JSON_TRUE, JSON_NUMBER, JSON_STRING, JSON_ARRAY, JSON_OBJECT } kind;
typedef struct { char *data; size_t size; } string;
typedef struct json {
    kind kind;
    size_t count, capacity;
    union { string text; struct json *items; struct field *fields; } as;
} json;
typedef struct field { string name; json value; } field;
typedef struct { const char *data; size_t size, at; } reader;

static void blank(reader *r) {
    while (r->at < r->size && strchr(" \t\r\n", r->data[r->at]) && r->data[r->at]) r->at++;
}
static char peek(reader *r) { return r->at < r->size ? r->data[r->at] : 0; }
static void expect(reader *r, char c) {
    blank(r);
    if (peek(r) != c) fail("invalid JSON");
    r->at++;
}
static string copy(const char *data, size_t size) {
    string s = {allocate(size), size};
    memcpy(s.data, data, size);
    return s;
}
static string read_string(reader *r) {
    expect(r, '"');
    size_t start = r->at;
    while (r->at < r->size && r->data[r->at] != '"') {
        if (r->data[r->at] == '\\' || (unsigned char)r->data[r->at] < 32) fail("unexpected escape");
        r->at++;
    }
    if (r->at == r->size) fail("invalid JSON");
    return copy(r->data + start, r->at++ - start);
}
static void *grow(void *items, size_t count, size_t *capacity, size_t each) {
    if (count < *capacity) return items;
    *capacity = *capacity ? *capacity * 2 : 4;
    void *grown = realloc(items, *capacity * each);
    if (!grown) fail("out of memory");
    return grown;
}
static json word(reader *r, const char *name, kind found) {
    size_t size = strlen(name);
    if (r->size - r->at < size || memcmp(r->data + r->at, name, size)) fail("invalid JSON");
    r->at += size;
    return (json){.kind = found};
}
static size_t digits(reader *r) {
    size_t start = r->at;
    while (peek(r) >= '0' && peek(r) <= '9') r->at++;
    if (r->at == start) fail("invalid JSON");
    return r->at - start;
}
static json number(reader *r) {
    size_t start = r->at;
    if (peek(r) == '-') r->at++;
    int zero = peek(r) == '0';
    if (digits(r) > 1 && zero) fail("invalid JSON");
    if (peek(r) == '.') { r->at++; digits(r); }
    if (peek(r) == 'e' || peek(r) == 'E') {
        r->at++;
        if (peek(r) == '+' || peek(r) == '-') r->at++;
        digits(r);
    }
    return (json){.kind = JSON_NUMBER, .as.text = copy(r->data + start, r->at - start)};
}
static json read_value(reader *r) {
    blank(r);
    char c = peek(r);
    if (c == '"') return (json){.kind = JSON_STRING, .as.text = read_string(r)};
    if (c == 'n') return word(r, "null", JSON_NULL);
    if (c == 't') return word(r, "true", JSON_TRUE);
    if (c == 'f') return word(r, "false", JSON_FALSE);
    if (c != '[' && c != '{') return number(r);
    r->at++;
    json found = {.kind = c == '[' ? JSON_ARRAY : JSON_OBJECT};
    char close = c == '[' ? ']' : '}';
    blank(r);
    if (peek(r) == close) { r->at++; return found; }
    for (;;) {
        if (c == '[') {
            json item = read_value(r);
            found.as.items = grow(found.as.items, found.count, &found.capacity, sizeof(json));
            found.as.items[found.count++] = item;
        } else {
            field f;
            f.name = read_string(r);
            expect(r, ':');
            f.value = read_value(r);
            found.as.fields = grow(found.as.fields, found.count, &found.capacity, sizeof(field));
            found.as.fields[found.count++] = f;
        }
        blank(r);
        if (peek(r) == ',') { r->at++; continue; }
        expect(r, close);
        return found;
    }
}
static uint64_t nodes(const json *value) {
    uint64_t total = 1;
    if (value->kind == JSON_ARRAY)
        for (size_t i = 0; i < value->count; i++) total += nodes(&value->as.items[i]);
    if (value->kind == JSON_OBJECT)
        for (size_t i = 0; i < value->count; i++) total += nodes(&value->as.fields[i].value);
    return total;
}
static void write_string(text *t, string s) {
    append(t, "\"", 1);
    for (size_t i = 0; i < s.size; i++)
        if (s.data[i] == '"' || s.data[i] == '\\' || (unsigned char)s.data[i] < 32) fail("unexpected escape");
    append(t, s.data, s.size);
    append(t, "\"", 1);
}
static void write_value(text *t, const json *value) {
    switch (value->kind) {
    case JSON_NULL: append(t, "null", 4); return;
    case JSON_TRUE: append(t, "true", 4); return;
    case JSON_FALSE: append(t, "false", 5); return;
    case JSON_NUMBER: append(t, value->as.text.data, value->as.text.size); return;
    case JSON_STRING: write_string(t, value->as.text); return;
    case JSON_ARRAY:
        append(t, "[", 1);
        for (size_t i = 0; i < value->count; i++) {
            if (i) append(t, ",", 1);
            write_value(t, &value->as.items[i]);
        }
        append(t, "]", 1);
        return;
    case JSON_OBJECT:
        append(t, "{", 1);
        for (size_t i = 0; i < value->count; i++) {
            if (i) append(t, ",", 1);
            write_string(t, value->as.fields[i].name);
            append(t, ":", 1);
            write_value(t, &value->as.fields[i].value);
        }
        append(t, "}", 1);
    }
}
static void drop(json *value) {
    if (value->kind == JSON_NUMBER || value->kind == JSON_STRING) free(value->as.text.data);
    if (value->kind == JSON_ARRAY) {
        for (size_t i = 0; i < value->count; i++) drop(&value->as.items[i]);
        free(value->as.items);
    }
    if (value->kind == JSON_OBJECT) {
        for (size_t i = 0; i < value->count; i++) {
            free(value->as.fields[i].name.data);
            drop(&value->as.fields[i].value);
        }
        free(value->as.fields);
    }
}
static text document(uint64_t size) {
    text t = {0, 0, 0};
    append(&t, "[", 1);
    for (uint64_t k = 0; k < size; k++) {
        char item[160];
        int length = snprintf(item, sizeof item, "%s{\"id\":%" PRIu64 ",\"name\":\"item %" PRIu64
            "\",\"tags\":[\"new\",\"blue\"],\"price\":%" PRIu64 "}", k ? "," : "", k, k, k * 3);
        append(&t, item, (size_t)length);
    }
    append(&t, "]", 1);
    return t;
}
static uint64_t json_step(const text *source, uint64_t check) {
    reader r = {source->data, source->size, 0};
    json value = read_value(&r);
    blank(&r);
    if (r.at != r.size) fail("invalid JSON");
    text t = {0, 0, 0};
    check = mix(check, nodes(&value));
    write_value(&t, &value);
    check = sample(t.data, t.size, check);
    free(t.data);
    drop(&value);
    return check;
}

/* ------------------------------------------------------------ Parser */

typedef struct expression {
    enum { NUMBER, ADD, MULTIPLY } kind;
    union { int64_t number; struct { struct expression *left, *right; } parts; } as;
} expression;

static void formula(text *t, int64_t at, uint64_t size) {
    if (size == 1) {
        char item[24];
        append(t, item, (size_t)snprintf(item, sizeof item, "%" PRId64, at % 17 - 8));
        return;
    }
    append(t, size == 2 ? "* " : "+ ", 2);
    formula(t, at, size / 2);
    append(t, " ", 1);
    formula(t, at + (int64_t)(size / 2), size - size / 2);
}
static int space(char c) { return c == ' ' || (c >= '\t' && c <= '\r'); }
static void skip(reader *r) { while (r->at < r->size && space(r->data[r->at])) r->at++; }

static expression *read_expression(reader *r) {
    skip(r);
    size_t start = r->at;
    while (r->at < r->size && !space(r->data[r->at])) r->at++;
    size_t size = r->at - start;
    const char *word = r->data + start;
    if (!size) fail("missing expression");
    expression *found = allocate(sizeof *found);
    if (size == 1 && (*word == '+' || *word == '*')) {
        found->kind = *word == '+' ? ADD : MULTIPLY;
        found->as.parts.left = read_expression(r);
        found->as.parts.right = read_expression(r);
        return found;
    }
    size_t i = word[0] == '-' || word[0] == '+';
    int64_t value = 0;
    if (i == size) fail("expected a number");
    for (; i < size; i++) {
        if (word[i] < '0' || word[i] > '9' || __builtin_mul_overflow(value, 10, &value)
            || __builtin_sub_overflow(value, word[i] - '0', &value)) fail("expected a number");
    }
    if (word[0] != '-' && __builtin_sub_overflow(0, value, &value)) fail("expected a number");
    found->kind = NUMBER;
    found->as.number = value;
    return found;
}
static int64_t evaluate(const expression *e) {
    if (e->kind == NUMBER) return e->as.number;
    int64_t left = evaluate(e->as.parts.left), right = evaluate(e->as.parts.right), result;
    if (e->kind == ADD ? __builtin_add_overflow(left, right, &result)
                       : __builtin_mul_overflow(left, right, &result)) fail("overflow");
    return result;
}
static void release_expression(expression *e) {
    if (e->kind != NUMBER) {
        release_expression(e->as.parts.left);
        release_expression(e->as.parts.right);
    }
    free(e);
}
static uint64_t parse_step(const text *source, uint64_t check) {
    reader r = {source->data, source->size, 0};
    expression *found = read_expression(&r);
    skip(&r);
    if (r.at != r.size) fail("trailing input");
    check = mix(check, (uint64_t)(evaluate(found) + 1000000000));
    release_expression(found);
    return check;
}

/* ------------------------------------------------------------ Words */

typedef struct { string word; uint64_t hash, count; } entry;

static text prose(uint64_t size) {
    text t = {0, 0, 0};
    for (uint64_t k = 0; k < size; k++) {
        char item[32];
        int length = snprintf(item, sizeof item, "%sWord%" PRIu64 ",", k ? " " : "", k * k % 1009);
        append(&t, item, (size_t)length);
    }
    return t;
}
static entry *find(entry *table, size_t capacity, const char *data, size_t size, uint64_t hash) {
    size_t i = hash & (capacity - 1);
    while (table[i].count && !(table[i].hash == hash && table[i].word.size == size
                               && !memcmp(table[i].word.data, data, size))) i = (i + 1) & (capacity - 1);
    return &table[i];
}
static entry *table_of(size_t capacity) {
    entry *table = calloc(capacity, sizeof *table);
    if (!table) fail("out of memory");
    return table;
}
static int common(const void *left, const void *right) {
    const entry *a = left, *b = right;
    if (a->count != b->count) return a->count > b->count ? -1 : 1;
    size_t size = a->word.size < b->word.size ? a->word.size : b->word.size;
    int order = memcmp(a->word.data, b->word.data, size);
    return order ? order : (a->word.size > b->word.size) - (a->word.size < b->word.size);
}
static uint64_t words_step(const text *source, uint64_t check) {
    size_t capacity = 16, used = 0, at = 0;
    entry *table = table_of(capacity);
    text word = {0, 0, 0};
    for (;;) {
        while (at < source->size && space(source->data[at])) at++;
        if (at == source->size) break;
        word.size = 0;
        uint64_t hash = 0xcbf29ce484222325;
        for (; at < source->size && !space(source->data[at]); at++) {
            char c = source->data[at];
            if (c == ',') continue;
            if (c >= 'A' && c <= 'Z') c += 'a' - 'A';
            append(&word, &c, 1);
            hash = mix(hash, (unsigned char)c);
        }
        hash ^= hash >> 32;
        entry *found = find(table, capacity, word.data, word.size, hash);
        if (found->count++) continue;
        found->word = copy(word.data, word.size);
        found->hash = hash;
        if (++used * 2 < capacity) continue;
        entry *larger = table_of(capacity * 2);
        for (size_t i = 0; i < capacity; i++)
            if (table[i].count)
                *find(larger, capacity * 2, table[i].word.data, table[i].word.size, table[i].hash) = table[i];
        free(table);
        table = larger;
        capacity *= 2;
    }
    size_t last = 0;
    for (size_t i = 0; i < capacity; i++) if (table[i].count) table[last++] = table[i];
    qsort(table, used, sizeof *table, common);
    for (size_t i = 0; i < used && i < 5; i++)
        check = sample(table[i].word.data, table[i].word.size, mix(check, table[i].count));
    for (size_t i = 0; i < used; i++) free(table[i].word.data);
    free(table);
    free(word.data);
    return check;
}

/* ------------------------------------------------------------ Program */

static int64_t now(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) fail("no clock");
    return (int64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}

int main(int count, char **arguments) {
    if (count != 4) fail("expected a workload, a size and a number of repeats");
    const char *workload = arguments[1];
    uint64_t size = strtoull(arguments[2], 0, 10), repeats = strtoull(arguments[3], 0, 10), check = 0;
    text source = {0, 0, 0};
    int64_t start;
    if (!strcmp(workload, "tree")) {
        start = now();
        for (uint64_t i = 0; i < repeats; i++) check = tree_step(size, i, check);
    } else if (!strcmp(workload, "text")) {
        start = now();
        for (uint64_t i = 0; i < repeats; i++) check = text_step(size, i, check);
    } else if (!strcmp(workload, "json")) {
        source = document(size);
        start = now();
        for (uint64_t i = 0; i < repeats; i++) check = json_step(&source, check);
    } else if (!strcmp(workload, "parse")) {
        formula(&source, 0, size);
        start = now();
        for (uint64_t i = 0; i < repeats; i++) check = parse_step(&source, check);
    } else if (!strcmp(workload, "words")) {
        source = prose(size);
        start = now();
        for (uint64_t i = 0; i < repeats; i++) check = words_step(&source, check);
    } else if (!strcmp(workload, "start")) {
        start = now();
    } else fail("unknown workload");
    int64_t stop = now();
    free(source.data);
    printf("%" PRIu64 " %" PRId64 "\n", check, stop - start);
    return 0;
}
