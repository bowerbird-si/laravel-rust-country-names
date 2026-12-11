<?php

/**
 * The PHP oracle for this port's conformance fixtures.
 *
 * Runs against the pinned laravel-lang/native-country-names in `composer.lock`, inside the image
 * named in `parity.toml`. Run it through `scripts/kit parity regenerate`, never by hand for
 * fixtures that get committed.
 *
 * Output contract (format version 1):
 * - `manifest.json` records where the fixtures came from;
 * - `inventory.json` lists every public method and public property the package declares (it has no cases);
 * - `countries.jsonl` holds one case per line: every data file in every sort order;
 * - `countries.json` holds one pretty-printed document whose `cases` are the edge cases and the helpers.
 */

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

// A Laravel application turns every warning into an exception (HandleExceptions). So does the
// oracle: a call that only works because PHP ignores a warning is recorded as a failure.
set_error_handler(static function (int $number, string $message, string $file = '', int $line = 0): bool {
    if ((error_reporting() & $number) && ! in_array($number, [E_DEPRECATED, E_USER_DEPRECATED], true)) {
        throw new ErrorException($message, 0, $number, $file, $line);
    }

    return true;
});

use Composer\InstalledVersions;
use Illuminate\Support\Collection;
use LaravelLang\LocaleList\Locale;
use LaravelLang\NativeCountryNames\CountryNames;
use LaravelLang\NativeCountryNames\Data\CountryData;
use LaravelLang\NativeCountryNames\Enums\SortBy;
use LaravelLang\NativeCountryNames\Helpers\Arr;
use LaravelLang\NativeCountryNames\Helpers\Path;
use LaravelLang\NativeCountryNames\Services\Filesystem;

const GENERATOR = 'conformance/php/generate.php';
const FORMAT_VERSION = 1;
const WITHOUT_CASES = ['manifest.json', 'inventory.json'];
const SORTS = ['none' => SortBy::None, 'key' => SortBy::Key, 'value' => SortBy::Value];

/** A backed enum of another project, as an application may pass: PHP reads its value. */
enum Display: string
{
    case French  = 'fr';
    case Nowhere = 'zz';
}

/** An int-backed enum is never empty, and its value is no file name. */
enum Rank: int
{
    case Zero = 0;
    case One  = 1;
}

$outDir = dirname(__DIR__) . '/fixtures';
if (! is_dir($outDir)) {
    mkdir($outDir, 0775, true);
}

/** The installed package, to take absolute paths out of what PHP reports. */
$package = dirname((new ReflectionClass(CountryNames::class))->getFileName(), 2);
$root    = dirname(__DIR__, 2);

/**
 * Encode for a fixture. Escapes nothing that JSON allows unescaped and fails loudly on bad input.
 */
function j(mixed $value, int $flags = 0): string
{
    return json_encode($value, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR | $flags);
}

/** The files this run wrote, to count their cases and to delete anything left over. */
$written = [];

function writeJson(string $name, mixed $data): void
{
    file_put_contents(dirname(__DIR__) . "/fixtures/{$name}", j($data, JSON_PRETTY_PRINT) . "\n");
    $GLOBALS['written'][] = $name;
}

/** One case per line: stable, diffable and greppable by case id. */
function writeJsonl(string $name, iterable $rows): void
{
    $text = '';
    foreach ($rows as $row) {
        $text .= j($row) . "\n";
    }
    file_put_contents(dirname(__DIR__) . "/fixtures/{$name}", $text);
    $GLOBALS['written'][] = $name;
}

/**
 * Run a call that is expected to succeed or to fail. Unexpected failures propagate and stop the
 * run; the caller says which with `$mayFail`.
 */
function outcome(callable $call, bool $mayFail = false): array
{
    try {
        return ['ok' => true, 'value' => $call()];
    } catch (Throwable $e) {
        if (! $mayFail) {
            throw $e;
        }

        return ['ok' => false, 'error' => $e::class, 'message' => scrub($e->getMessage())];
    }
}

/** An absolute path of the installed package becomes `<package>`, so the fixtures hold no install path. */
function scrub(string $text): string
{
    return str_replace([$GLOBALS['package'], $GLOBALS['root']], ['<package>', '<repo>'], $text);
}

/** Turn `[id => value]` into `[{id, value}]` rows. */
function rows(array $cases): array
{
    return array_map(fn ($id, $value) => ['id' => $id, 'value' => $value], array_keys($cases), $cases);
}

/** An ordered array as `[key, value]` rows, in its order. */
function pairs(array $values): array
{
    return array_map(fn ($key, $value) => [$key, $value], array_keys($values), $values);
}

/** The collection `get()` returns, as `[locale, [code, native, localized]]` rows in its order. */
function countries(Collection $value): array
{
    return $value->map(fn (CountryData $country) => [$country->code, $country->native, $country->localized])->all();
}

$files = array_map(fn ($file) => basename($file, '.json'), glob("{$package}/data/*.json") ?: []);
sort($files);

// ---------------------------------------------------------------------------
// 1. Inventory: every public method and public property the package declares, so a test can
//    check that the coverage matrix leaves nothing out.
// ---------------------------------------------------------------------------
$inventory = ['methods' => [], 'properties' => []];
foreach ([CountryNames::class, CountryData::class, SortBy::class, Arr::class, Path::class, Filesystem::class] as $class) {
    $reflection = new ReflectionClass($class);
    foreach ($reflection->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
        if ($method->getDeclaringClass()->getName() !== $class) {
            continue;
        }

        $inventory['methods'][] = [
            'method'      => $class . '::' . $method->getName(),
            'parameters'  => array_map(fn ($p) => '$' . $p->getName(), $method->getParameters()),
            'return'      => (string) $method->getReturnType(),
        ];
    }
    foreach ($reflection->getProperties(ReflectionProperty::IS_PUBLIC) as $property) {
        $inventory['properties'][] = $class . '::$' . $property->getName();
    }
}
writeJson('inventory.json', $inventory);

// ---------------------------------------------------------------------------
// 2. Every data file in every sort order: the rows of the list, with the keys of the collection.
// ---------------------------------------------------------------------------
$sweep = [];
foreach ($files as $file) {
    foreach (SORTS as $sort => $sortBy) {
        $sweep["countries:{$file}:{$sort}"] = pairs(countries(CountryNames::get($file, $sortBy)));
    }
}
writeJsonl('countries.jsonl', rows($sweep));

// ---------------------------------------------------------------------------
// 3. `get()` on the edge cases, the default, and the helpers.
// ---------------------------------------------------------------------------
$inputs = [
    'null'         => null,
    'empty'        => '',
    'zero'         => '0',
    'en'           => 'en',
    'upper'        => 'FR',
    'native'       => '_native',
    'unknown'      => 'qwerty',
    'enum-fr'      => Locale::French,
    'enum-other'   => Display::French,
    'enum-nowhere' => Display::Nowhere,
    'enum-zero'    => Rank::Zero,
    'enum-one'     => Rank::One,
    'path'         => '../data/en',
    'path-native'  => '_native/../fr',
    'path-root'    => '/../data/fr',
];

$cases = [];
foreach ($inputs as $id => $locale) {
    foreach (SORTS as $sort => $sortBy) {
        $cases["countries:get:{$id}:{$sort}"] = pairs(countries(CountryNames::get($locale, $sortBy)));
    }
}

// A path in the locale reaches another file of the package, as a plain code does.
$cases['countries:get:path-is-english']   = CountryNames::get('../data/en') == CountryNames::get('en');
$cases['countries:get:path-root-is-french'] = CountryNames::get('/../data/fr') == CountryNames::get('fr');
$cases['countries:get:default-is-not-english'] = CountryNames::get() == CountryNames::get('en');
$cases['countries:get:count']             = CountryNames::get()->count();
$cases['countries:get:class']             = CountryNames::get()::class;
$cases['countries:get:item-class']        = CountryNames::get()->first()::class;
$cases['countries:get:item-interfaces']   = class_implements(CountryData::class);
$cases['countries:get:json-object']       = str_starts_with(json_encode(CountryNames::get('fr', SortBy::Key)), '{"af":{"code":"ZA"');

// The default display locale, changed before the call.
CountryNames::$default = 'fr';
foreach (['null' => null, 'unknown' => 'qwerty', 'empty' => '', 'native' => '_native'] as $id => $locale) {
    $cases["countries:default-fr:{$id}"] = pairs(countries(CountryNames::get($locale)));
}
$cases['countries:default-fr:null-key']   = pairs(countries(CountryNames::get(null, SortBy::Key)));
CountryNames::$default = 'nowhere';
$cases['countries:default-missing:null']    = outcome(fn () => CountryNames::get()->count(), mayFail: true);
$cases['countries:default-missing:unknown'] = outcome(fn () => CountryNames::get('qwerty')->count(), mayFail: true);
$cases['countries:default-missing:en']      = outcome(fn () => CountryNames::get('en')->count(), mayFail: true);
CountryNames::$default = '_native';

// Other types than the signature takes.
$cases['countries:input:int']  = outcome(fn () => CountryNames::get(1)->count(), mayFail: true);
$cases['countries:input:array'] = outcome(fn () => CountryNames::get(['fr'])->count(), mayFail: true);

// One country out of the collection, as an application reads it.
foreach (['none' => SortBy::None, 'key' => SortBy::Key, 'value' => SortBy::Value] as $sort => $sortBy) {
    $cases["countries:lookup:fr:{$sort}:de"]   = CountryNames::get('fr', $sortBy)->get('de')->toArray();
    $cases["countries:lookup:fr:{$sort}:de_CH"] = CountryNames::get('fr', $sortBy)->get('de_CH')->toArray();
}
$cases['countries:lookup:fr:none:unknown']  = CountryNames::get('fr')->get('zz');
$cases['countries:lookup:fr:none:upper']    = CountryNames::get('fr')->get('DE');
$cases['countries:lookup:default:none:de']  = CountryNames::get()->get('de')->toArray();
$cases['countries:lookup:default:none:en']  = CountryNames::get()->get('en')->toArray();

// `CountryData`: its properties and what its `toArray()` gives.
$cases['countries:data:to-array']   = (new CountryData('FR', 'France', 'Frankreich'))->toArray();
$cases['countries:data:properties'] = get_object_vars(new CountryData('FR', 'France', 'Frankreich'));
$cases['countries:data:json']       = json_encode(new CountryData('FR', 'France', 'Frankreich'));
$cases['countries:data:collection'] = CountryNames::get('fr')->toArray()['de'];
$cases['countries:data:first']      = get_object_vars(CountryNames::get('fr', SortBy::Key)->first());

// `SortBy`.
$cases['countries:sort-by-cases']  = array_map(fn (SortBy $sort) => [$sort->name, $sort->value], SortBy::cases());
$cases['countries:sort-by-default'] = (new ReflectionParameter([CountryNames::class, 'get'], 'sortBy'))->getDefaultValue()->value;
$cases['countries:sort-by-is-backed'] = SortBy::cases()[0] instanceof BackedEnum;

// The enum of laravel-lang/locale-list names the same locales as the data files.
$cases['countries:enum-values']      = Locale::values();
$cases['countries:enum-without-file'] = array_values(array_diff(Locale::values(), array_diff($files, ['_native'])));
$cases['countries:file-without-enum'] = array_values(array_diff(array_diff($files, ['_native']), Locale::values()));
$cases['countries:enum-fr']          = Locale::from('fr')->value;

// `Path`.
foreach (['en' => true, '_native' => true, 'unknown' => false, '' => false, '0' => false, 'upper' => false, '../data/en' => true] as $code => $expected) {
    $cases["countries:path-exists:{$code}"] = [Path::exists((string) $code), $expected];
}
$cases['countries:path-resolve-real']  = scrub((string) Path::resolve('en'));
$cases['countries:path-resolve-plain'] = scrub((string) Path::resolve('en', false));
$cases['countries:path-resolve-unknown'] = Path::resolve('qwerty');

// `Filesystem`.
$cases['countries:filesystem-load-missing'] = Filesystem::load('/nonexistent/laravel-rust-country-names.json');
$cases['countries:filesystem-load-directory'] = outcome(fn () => count(Filesystem::load(__DIR__)), mayFail: true);
$cases['countries:filesystem-load-native'] = count(Filesystem::load(Path::resolve('_native')));
$cases['countries:filesystem-load-row']    = Filesystem::load(Path::resolve('en'))['fr'];

// `store()` reads `PRETTY_JSON` through `env()`, which needs phpoption/phpoption: a package that
// `illuminate/support` only suggests. With the package's own requirements installed, the call fails.
$temp = sys_get_temp_dir() . '/laravel-rust-country-names-' . getmypid() . '.json';
$cases['countries:filesystem-store'] = outcome(
    fn () => Filesystem::store($temp, ['fr' => ['code' => 'FR', 'native' => 'France', 'localized' => 'Frankreich']]),
    mayFail: true
);
if (is_file($temp)) {
    unlink($temp);
}

// `Arr`.
$sample = ['b' => '2', 'a' => '10', 'c' => 'x'];
$named  = ['b' => ['code' => 'DE', 'name' => 'Germany'], 'a' => ['code' => 'FR', 'name' => 'France'], 'c' => ['code' => 'BE', 'name' => 'Belgium']];
foreach (SORTS as $sort => $sortBy) {
    $cases["countries:arr-sort-by-{$sort}"]       = pairs(Arr::sortBy($sample, $sortBy));
    $cases["countries:arr-sort-named-by-{$sort}"] = pairs(Arr::sortBy($named, $sortBy));
}
$cases['countries:arr-sort']  = pairs(Arr::sort($named));
$cases['countries:arr-ksort'] = pairs(Arr::ksort($sample));
$cases['countries:arr-sort-rows-without-name'] = pairs(Arr::sort(['b' => ['code' => 'DE'], 'a' => ['code' => 'FR']]));
$cases['countries:arr-sort-keeps-equal-in-file-order'] = array_keys(Arr::sort(['b' => ['name' => 'x'], 'a' => ['name' => 'x'], 'c' => ['name' => 'a']]));
$cases['countries:arr-sort-bytes-not-letters'] = array_keys(Arr::sort(['z' => ['name' => 'Zimbabwe'], 'e' => ['name' => 'Éthiopie']]));

writeJson('countries.json', ['cases' => rows($cases)]);

// ---------------------------------------------------------------------------
// 4. The manifest, and nothing left over.
// ---------------------------------------------------------------------------
$versions = [];
// `illuminate/support` is here too: its `env()` decides whether `Filesystem::store()` can run.
foreach (['laravel-lang/native-country-names', 'laravel-lang/locale-list', 'illuminate/collections', 'illuminate/support', 'dragon-code/support'] as $name) {
    $versions[$name] = InstalledVersions::getPrettyVersion($name);
}

$caseCount = 0;
foreach (glob("{$outDir}/*") ?: [] as $file) {
    $name = basename($file);
    if (in_array($name, WITHOUT_CASES, true)) {
        continue;
    }
    if (! in_array($name, $written, true)) {
        unlink($file);
        continue;
    }
    if (str_ends_with($name, '.jsonl')) {
        $caseCount += count(file($file));
    } else {
        $caseCount += count(json_decode(file_get_contents($file), true, flags: JSON_THROW_ON_ERROR)['cases']);
    }
}

writeJson('manifest.json', [
    'generator'       => GENERATOR,
    'php'             => PHP_VERSION,
    'packages'        => $versions,
    'upstream_commit' => InstalledVersions::getReference('laravel-lang/native-country-names'),
    'format_version'  => FORMAT_VERSION,
    'cases'           => $caseCount,
]);
