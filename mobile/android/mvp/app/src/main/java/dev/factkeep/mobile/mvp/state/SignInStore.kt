package dev.factkeep.mobile.mvp.state

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.security.KeyStore
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey

/** What a successful sign-in leaves on this device: the server address and the sign-in key. */
data class SavedSignIn(val address: String, val key: String)

/**
 * The saved sign-in for auto sign-in, kept with the Android Keystore and no new dependencies.
 *
 * SharedPreferences hold the server address plus the Base64 IV and AES-256-GCM ciphertext of the key
 * (see SignInCrypto); the AES key lives in the AndroidKeyStore under ALIAS (AES-256, GCM, no
 * padding) and never leaves it. load() treats a missing, unreadable, tampered or invalidated key as
 * "no saved sign-in" (and forgets the broken entry); the app's savedSignIn is the only in-memory
 * copy. The key is never logged.
 */
class SignInStore(context: Context) {
    private val prefs = context.applicationContext.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    /** Returns the saved sign-in, or null when none is stored / it can no longer be opened. */
    fun load(): SavedSignIn? {
        val address = prefs.getString(KEY_ADDRESS, null)?.trim()?.takeIf { it.isNotEmpty() } ?: return null
        val iv = prefs.getString(KEY_IV, null) ?: run { reset(); return null }
        val ciphertext = prefs.getString(KEY_CIPHERTEXT, null) ?: run { reset(); return null }
        return try {
            val secret = existingKey() ?: run { reset(); return null }
            val key = SignInCrypto.open(secret, SignInCrypto.Sealed(iv = iv, ciphertext = ciphertext), address)
            if (key.isNullOrBlank()) {
                reset()
                null
            } else {
                SavedSignIn(address = address, key = key)
            }
        } catch (error: Exception) {
            reset()
            null
        }
    }

    /** Encrypts and stores the key for address. Only call after a successful connect. */
    fun save(address: String, key: String): Boolean {
        val cleanAddress = address.trim()
        if (cleanAddress.isEmpty() || key.isEmpty()) return false
        return try {
            val sealed = sealWithKey(cleanAddress, key) ?: return false
            prefs.edit()
                .putString(KEY_ADDRESS, cleanAddress)
                .putString(KEY_IV, sealed.iv)
                .putString(KEY_CIPHERTEXT, sealed.ciphertext)
                .apply()
            true
        } catch (error: Exception) {
            reset()
            false
        }
    }

    /**
     * Forgets the saved sign-in: the three stored values AND the Keystore alias (round 26, L-07).
     * Sign-out then truly forgets the device key; a later save generates a fresh alias.
     */
    fun clear() {
        prefs.edit().remove(KEY_ADDRESS).remove(KEY_IV).remove(KEY_CIPHERTEXT).apply()
        deleteKeyQuietly()
    }

    private fun sealWithKey(address: String, key: String): SignInCrypto.Sealed? {
        return try {
            SignInCrypto.seal(secretKey(), key, address)
        } catch (error: Exception) {
            null
        } ?: run {
            // A key invalidated by the Keystore (e.g. after a lock-screen change) is replaced once.
            reset()
            try {
                SignInCrypto.seal(secretKey(), key, address)
            } catch (error: Exception) {
                null
            }
        }
    }

    private fun reset() {
        clear()
    }

    private fun keyStore(): KeyStore = KeyStore.getInstance(ANDROID_KEYSTORE).apply { load(null) }

    private fun existingKey(): SecretKey? = keyStore().getKey(ALIAS, null) as? SecretKey

    private fun secretKey(): SecretKey {
        existingKey()?.let { return it }
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, ANDROID_KEYSTORE)
        generator.init(
            KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build(),
        )
        return generator.generateKey()
    }

    private fun deleteKeyQuietly() {
        try {
            keyStore().deleteEntry(ALIAS)
        } catch (error: Exception) {
            // Nothing else to do: the saved entry is already gone, so the next save makes a new key.
        }
    }

    internal companion object {
        const val ANDROID_KEYSTORE = "AndroidKeyStore"
        const val ALIAS = "factkeep.device.key.v1"
        const val PREFS = "factkeep.signin"
        const val KEY_ADDRESS = "address"
        const val KEY_IV = "iv"
        const val KEY_CIPHERTEXT = "ciphertext"
    }
}
