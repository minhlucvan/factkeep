// A small Excel file, written by hand: one sheet, words and numbers. No library is needed for that.
import { crc32 } from 'node:zlib';

const xml = body => Buffer.from('<?xml version="1.0" encoding="UTF-8" standalone="yes"?>' + body);
const main = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main', types = 'http://schemas.openxmlformats.org/package/2006/content-types', rels = 'http://schemas.openxmlformats.org/package/2006/relationships', office = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships';
const safe = words => String(words).replaceAll('&', '&amp;').replaceAll('<', '&lt;');

/** `rows` are lists of words and numbers. The first row is the head. */
export function book(sheet, rows) {
  const cell = (value, x, y) => typeof value === 'number' ? `<c r="${'ABCDEFGH'[x]}${y + 1}"><v>${value}</v></c>` : `<c r="${'ABCDEFGH'[x]}${y + 1}" t="inlineStr"><is><t>${safe(value)}</t></is></c>`;
  const data = rows.map((row, y) => `<row r="${y + 1}">${row.map((value, x) => cell(value, x, y)).join('')}</row>`).join('');
  return zip({
    '[Content_Types].xml': xml(`<Types xmlns="${types}"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>`),
    '_rels/.rels': xml(`<Relationships xmlns="${rels}"><Relationship Id="rId1" Type="${office}/officeDocument" Target="xl/workbook.xml"/></Relationships>`),
    'xl/workbook.xml': xml(`<workbook xmlns="${main}" xmlns:r="${office}"><sheets><sheet name="${safe(sheet)}" sheetId="1" r:id="rId1"/></sheets></workbook>`),
    'xl/_rels/workbook.xml.rels': xml(`<Relationships xmlns="${rels}"><Relationship Id="rId1" Type="${office}/worksheet" Target="worksheets/sheet1.xml"/></Relationships>`),
    'xl/worksheets/sheet1.xml': xml(`<worksheet xmlns="${main}"><cols><col min="1" max="1" width="24" customWidth="1"/><col min="2" max="2" width="22" customWidth="1"/></cols><sheetData>${data}</sheetData></worksheet>`),
  });
}

/** The parts one after the other, not packed. */
function zip(parts) {
  const files = [], list = []; let at = 0;
  for (const [name, bytes] of Object.entries(parts)) {
    const said = Buffer.from(name), head = Buffer.alloc(26); // From the version needed to the length of the name and of what else there is.
    head.writeUInt16LE(20, 0); head.writeUInt16LE(33, 8); head.writeUInt32LE(crc32(bytes), 10); head.writeUInt32LE(bytes.length, 14); head.writeUInt32LE(bytes.length, 18); head.writeUInt16LE(said.length, 22);
    const one = Buffer.concat([Buffer.from('PK\x03\x04'), head, said, bytes]), more = Buffer.alloc(14); more.writeUInt32LE(at, 10);
    files.push(one); list.push(Buffer.concat([Buffer.from('PK\x01\x02'), Buffer.from([20, 0]), head, more, said])); at += one.length;
  }
  const end = Buffer.alloc(18); end.writeUInt16LE(list.length, 4); end.writeUInt16LE(list.length, 6); end.writeUInt32LE(Buffer.concat(list).length, 8); end.writeUInt32LE(at, 12);
  return Buffer.concat([...files, ...list, Buffer.from('PK\x05\x06'), end]);
}
