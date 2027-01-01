package dev.factkeep.mobile.mvp.state

import java.util.Base64
import javax.crypto.Cipher
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Pure AES-256-GCM envelope for the on-device saved sign-in (no Android imports, JVM-tested).
 *
 * The key itself never appears in SharedPreferences in the clear: only a 12-byte random IV and the
 * ciphertext are stored (Base64). The server address is bound in as GCM additional authenticated
 * data, so a stored key cannot be replayed against another address. The Android Keystore owns the
 * AES key (alias factkeep.device.key.v1); this object only seals and opens with a supplied SecretKey.
 * Null means "no usable saved sign-in" (bad envelope, wrong key, wrong address, tampered bytes).
 */
object SignInCrypto {
    const val TRANSFORMATION: String = "AES/GCM/NoPadding"
    const val IV_BYTES: Int = 12
    const val TAG_BITS: Int = 128

    /** What SharedPreferences holds for the saved key: Base64 IV + Base64 ciphertext. */
    data class Sealed(val iv: String, val ciphertext: String)

    fun b64(bytes: ByteArray): String = Base64.getEncoder().encodeToString(bytes)

    fun unb64(text: String): ByteArray? = try {
        Base64.getDecoder().decode(text)
    } catch (error: IllegalArgumentException) {
        null
    }

    /** Encrypts plaintext under secretKey, binding address as AAD. Returns null on any failure. */
    fun seal(secretKey: SecretKey, plaintext: String, address: String): Sealed? {
        if (plaintext.isEmpty() || secretKey.algorithm != "AES") return null
        return try {
            // Let the cipher choose the IV: the Android Keystore refuses caller-provided IVs while
            // randomized encryption is on, and the generated 12-byte GCM IV is stored with the ciphertext.
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.ENCRYPT_MODE, secretKey)
            val iv = cipher.iv
            if (iv == null || iv.size != IV_BYTES) return null
            cipher.updateAAD(address.toByteArray(Charsets.UTF_8))
            val ciphertext = cipher.doFinal(plaintext.toByteArray(Charsets.UTF_8))
            Sealed(iv = b64(iv), ciphertext = b64(ciphertext))
        } catch (error: Exception) {
            null
        }
    }

    /** Decrypts a sealed key for address. Returns null for a bad envelope, wrong key/address or tamper. */
    fun open(secretKey: SecretKey, sealed: Sealed, address: String): String? {
        if (secretKey.algorithm != "AES") return null
        val iv = unb64(sealed.iv) ?: return null
        val ciphertext = unb64(sealed.ciphertext) ?: return null
        if (iv.size != IV_BYTES || ciphertext.size <= TAG_BITS / 8) return null
        return try {
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.DECRYPT_MODE, secretKey, GCMParameterSpec(TAG_BITS, iv))
            cipher.updateAAD(address.toByteArray(Charsets.UTF_8))
            val plaintext = String(cipher.doFinal(ciphertext), Charsets.UTF_8)
            plaintext.ifEmpty { null }
        } catch (error: Exception) {
            null
        }
    }
}
