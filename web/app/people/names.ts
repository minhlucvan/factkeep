/** The name that programs use for a person, such as `people/zoe-long`. Nothing, if no letter or number is left. */
export function keyOfPerson(name: string): string | undefined {
  const plain = name
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");
  return plain ? `people/${plain}` : undefined;
}
