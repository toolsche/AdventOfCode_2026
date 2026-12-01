from pathlib import Path

def read_numbers(file_path):
    with open(file_path, encoding="utf-8", mode="r") as file:
        return [int(x) for line in file for x in line.split()]


def zaehle_haeufigkeiten(zahlen):
    haeufigkeit = {}
    for z in zahlen:
        haeufigkeit[z] = haeufigkeit.get(z, 0) + 1
    return haeufigkeit

if __name__ == "__main__":
    zahlen = read_numbers("input.txt")
    haeufigkeiten = zaehle_haeufigkeiten(zahlen)

    prdMax = 1
    for zahl, anzahl in sorted(haeufigkeiten.items(), key=lambda x: -x[1])[:3]:
        prdMax *= zahl
        print(f"{zahl}: {anzahl}x")
    print(f"Produkt der drei haeufigsten Zahlen: {prdMax}")

    prdMin = 1
    for zahl, anzahl in sorted(haeufigkeiten.items(), key=lambda x: x[1])[:3]:
        prdMin *= zahl
        print(f"{zahl}: {anzahl}x")
    print(f"Produkt der drei am wenigsten haeufigen Zahlen: {prdMin}")