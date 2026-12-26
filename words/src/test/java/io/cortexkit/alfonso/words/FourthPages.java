package io.cortexkit.alfonso.words;

import io.cortexkit.alfonso.bridge.OfFeature;
import io.cortexkit.alfonso.bridge.TestHooks;
import io.cortexkit.alfonso.bridge.Content;
import io.cortexkit.alfonso.bridge.FieldFacts;
import io.cortexkit.alfonso.bridge.Given;
import io.cortexkit.alfonso.bridge.bytes.Reader;
import io.cortexkit.alfonso.bridge.features.CatalogPage;
import io.cortexkit.alfonso.bridge.features.ConnectionsPage;
import io.cortexkit.alfonso.bridge.features.Page;

import java.util.ArrayList;
import java.util.List;
import java.util.function.Predicate;

/** Core-invented pages of the catalog and of connections, straight from the generator that bridge/ uses. */
final class FourthPages {
    private final Reader reader = new Reader();

    FourthPages(long seed) {
        TestHooks.INSTANCE.begin(seed);
    }

    private Page nextPage() {
        return ((OfFeature.Page) reader.next(TestHooks.INSTANCE.featurePage()).getFeature()).getPage();
    }

    List<CatalogPage> catalogs(int count, Predicate<CatalogPage> filter) {
        List<CatalogPage> found = new ArrayList<>();
        for (int i = 0; i < 100_000 && found.size() < count; i++) {
            Page page = nextPage();
            if (page instanceof Page.Catalog catalog && filter.test(catalog.getCatalogPage())) {
                found.add(catalog.getCatalogPage());
            }
        }
        if (found.size() < count) throw new AssertionError("only found " + found.size() + " catalog pages, wanted " + count);
        return found;
    }

    List<ConnectionsPage> connections(int count, Predicate<ConnectionsPage> filter) {
        List<ConnectionsPage> found = new ArrayList<>();
        for (int i = 0; i < 100_000 && found.size() < count; i++) {
            Page page = nextPage();
            if (page instanceof Page.Connections connections && filter.test(connections.getConnectionsPage())) {
                found.add(connections.getConnectionsPage());
            }
        }
        if (found.size() < count) throw new AssertionError("only found " + found.size() + " connection pages, wanted " + count);
        return found;
    }

    FieldFacts firstFieldWithStrip() {
        for (int i = 0; i < 200_000; i++) {
            var down = reader.next(TestHooks.INSTANCE.example());
            Given given = down.getNext().getGiven();
            if (given instanceof Given.Batch batch) {
                Content content = batch.getBatch().getContent();
                if (content instanceof Content.Fields fields) {
                    for (FieldFacts field : fields.getFacts().getFields()) {
                        if (field.getStrip() != null) return field;
                    }
                }
            }
        }
        throw new AssertionError("no field with a strip among the core's examples");
    }
}
