package dev.factkeep.mobile.mvp.state

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.SecretKeySpec

/**
 * JVM tests for the pure part of the saved sign-in (SignInCrypto): the AES-256-GCM envelope that
 * SharedPreferences hold, with the server address bound as AAD. The Android Keystore key creation
 * and the phone storage are covered by the emulator walk (auto sign-in, sign out, relaunch); this
 * covers seal/open, fresh IVs, wrong address, wrong key, tampering and malformed envelopes without
 * any Android class.
 */
class SignInCryptoTest {

    private val address = "http://127.0.0.1:4864"

    private fun aesKey(): SecretKey = KeyGenerator.getInstance("AES").apply { init(256) }.generateKey()

    @Test
    fun sealAndOpenRoundTripWithAddressAsAad() {
        val key = aesKey()
        val sealed = SignInCrypto.seal(key, "sample-secret-value", address)
        assertNotNull("seal must produce an envelope", sealed)
        sealed!!
        val iv = SignInCrypto.unb64(sealed.iv)
        val ciphertext = SignInCrypto.unb64(sealed.ciphertext)
        assertNotNull(iv)
        assertNotNull(ciphertext)
        assertEquals("the IV is 12 random bytes", SignInCrypto.IV_BYTES, iv!!.size)
        assertTrue("ciphertext carries the 16-byte GCM tag", ciphertext!!.size > SignInCrypto.TAG_BITS / 8)
        assertEquals("sample-secret-value", SignInCrypto.open(key, sealed, address))
    }

    @Test
    fun everySealUsesAFreshIvAndCiphertext() {
        val key = aesKey()
        val first = SignInCrypto.seal(key, "same-key", address)!!
        val second = SignInCrypto.seal(key, "same-key", address)!!
        assertNotEquals("fresh IV per seal", first.iv, second.iv)
        assertNotEquals("fresh ciphertext per seal", first.ciphertext, second.ciphertext)
        assertEquals("same-key", SignInCrypto.open(key, first, address))
        assertEquals("same-key", SignInCrypto.open(key, second, address))
    }

    @Test
    fun openRejectsAnotherAddress() {
        val key = aesKey()
        val sealed = SignInCrypto.seal(key, "sample-secret-value", address)!!
        assertNull("the address is bound as AAD", SignInCrypto.open(key, sealed, "http://127.0.0.1:4865"))
        assertNull("a prefix of the address is a different AAD", SignInCrypto.open(key, sealed, "http://127.0.0.1"))
    }

    @Test
    fun openRejectsWrongKeyAndTamperedBytes() {
        val key = aesKey()
        val sealed = SignInCrypto.seal(key, "sample-secret-value", address)!!
        assertNull("another key cannot open it", SignInCrypto.open(aesKey(), sealed, address))

        val ciphertext = SignInCrypto.unb64(sealed.ciphertext)!!
        val flippedCt = ciphertext.copyOf().also { it[0] = (it[0].toInt() xor 0x01).toByte() }
        assertNull(
            "tampered ciphertext fails the tag",
            SignInCrypto.open(key, SignInCrypto.Sealed(sealed.iv, SignInCrypto.b64(flippedCt)), address),
        )

        val iv = SignInCrypto.unb64(sealed.iv)!!
        val flippedIv = iv.copyOf().also { it[0] = (it[0].toInt() xor 0x01).toByte() }
        assertNull(
            "tampered IV fails",
            SignInCrypto.open(key, SignInCrypto.Sealed(SignInCrypto.b64(flippedIv), sealed.ciphertext), address),
        )
    }

    @Test
    fun malformedEnvelopesAndBadKeysReturnNull() {
        val key = aesKey()
        val valid = SignInCrypto.seal(key, "k", address)!!
        // Not Base64; short IV; ciphertext shorter than the tag; wrong key algorithm.
        assertNull(SignInCrypto.open(key, SignInCrypto.Sealed("not base64!!", "also !!"), address))
        assertNull(SignInCrypto.open(key, SignInCrypto.Sealed(SignInCrypto.b64(ByteArray(4)), valid.ciphertext), address))
        assertNull(SignInCrypto.open(key, SignInCrypto.Sealed(valid.iv, SignInCrypto.b64(ByteArray(4))), address))
        assertNull(SignInCrypto.open(key, SignInCrypto.Sealed("", ""), address))
        val notAes = SecretKeySpec(ByteArray(32) { 7 }, "HmacSHA256")
        assertNull("seal refuses a non-AES key", SignInCrypto.seal(notAes, "k", address))
        assertNull("open refuses a non-AES key", SignInCrypto.open(notAes, valid, address))
        assertNull("a blank key is never sealed", SignInCrypto.seal(key, "", address))
    }

    @Test
    fun base64HelpersRoundTripAndRejectGarbage() {
        val bytes = byteArrayOf(0, 1, 2, 127, -1, -128)
        val encoded = SignInCrypto.b64(bytes)
        assertTrue(encoded.isNotEmpty())
        assertEquals(bytes.toList(), SignInCrypto.unb64(encoded)!!.toList())
        assertNull("garbage Base64 decodes to null", SignInCrypto.unb64("***"))
        assertNull(SignInCrypto.unb64("a"))
    }
}
