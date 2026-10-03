use super::*;
#[test]
fn receipt_identity_and_mutation_roll_back_together() {
    let root = std::env::temp_dir().join(format!("echo-tool-receipt-{}", uuid::Uuid::now_v7()));
    let catalog = crate::open_catalog(&root.join("catalog.sqlite")).unwrap();
    let receipt = EditorToolReceipt {
        request_hash: "a".repeat(64),
        payload_json: "{\"ok\":true}".into(),
    };
    let result = catalog.with_transaction(|tx| {
        initialize_editor_tool_identity(tx, &uuid::Uuid::now_v7().to_string())?;
        store_editor_tool_receipt(tx, "key-1", &receipt)?;
        set_editor_tool_pending_export(tx, Some("key-1"))?;
        Err::<(), _>(invalid("injected rollback"))
    });
    assert!(result.is_err());
    catalog
        .with_transaction(|tx| {
            assert!(editor_tool_identity(tx)?.is_none());
            assert!(editor_tool_receipt(tx, "key-1")?.is_none());
            assert!(editor_tool_pending_export(tx)?.is_none());
            store_editor_tool_receipt(tx, "key-1", &receipt)?;
            assert!(
                store_editor_tool_receipt(
                    tx,
                    "key-1",
                    &EditorToolReceipt {
                        request_hash: "b".repeat(64),
                        ..receipt.clone()
                    }
                )
                .is_err()
            );
            assert!(store_editor_tool_receipt(tx, "../bad", &receipt).is_err());
            assert!(
                store_editor_tool_receipt(
                    tx,
                    "large",
                    &EditorToolReceipt {
                        payload_json: format!("\"{}\"", "x".repeat(32768)),
                        ..receipt.clone()
                    }
                )
                .is_err()
            );
            assert_eq!(editor_tool_receipt(tx, "key-1")?, Some(receipt.clone()));
            Ok::<_, CatalogError>(())
        })
        .unwrap();
    drop(catalog);
    std::fs::remove_dir_all(root).unwrap();
}
