// Made by rust/phone-mirror from alfonso-rules/crates/phone-signed/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signed

/** What a yes to a permission does. */
enum class Decision { Install, Use, InstallAndUse, KeepExisting }

/** What a program may do with entries of the vault: read their values, or only see that they exist. */
enum class VaultRight { Read, List }

/** What an ability does with a thing. */
enum class Effect { Read, Change, Send }

/** The Fonso's own word on whether a command can be undone. */
enum class Undoable { Yes, No, Unknown }

/** What kind of thing a permission is about. */
enum class ResourceKind { Repository, Account, MailDomain, Host, Folder, Target, Email, Website }

/** What kind of thing it is that a permission lets somebody use. */
enum class SubjectKind { Bot, Connection, Package, Ability, Credential, Secret }
