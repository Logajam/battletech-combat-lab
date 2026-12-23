// Copyright (C) 2026 the BattleROM project. GNU GPL v3 or later (LICENSE). Run against a build of MegaMek (never edited): writes its infantry weapons,
// armor kits, battle armor weapons, what each weapon does to conventional infantry, and the numbers MegaMek computes for every infantry file, one line
// each. `tools/build_infantry_db.py` turns that into `mechsim/infantry.json`. Usage: java MegaMekInfantryDump MEKFILES_DIR OUT.tsv
import java.io.*; import java.nio.file.*; import java.util.*; import java.util.stream.*;
import megamek.common.loaders.*; import megamek.common.units.*; import megamek.common.equipment.*; import megamek.common.equipment.enums.*; import megamek.common.battleArmor.*;
import megamek.common.weapons.infantry.*;
public class MegaMekInfantryDump { public static void main(String[] a) throws Exception {
  EquipmentType.initializeTypes();
  PrintStream o=new PrintStream(new FileOutputStream(a[1]),false,"UTF-8");
  for(Enumeration<EquipmentType> en=EquipmentType.getAllTypes(); en.hasMoreElements();){ EquipmentType e=en.nextElement();
    String names=Collections.list(e.getNames()).stream().collect(Collectors.joining("|"));
    if(e instanceof WeaponType w){ o.println("VS\t"+e.getInternalName()+"\t"+w.getInfantryDamageClass()+"\t"+names); StringBuilder f=new StringBuilder(); for(WeaponTypeFlag x:WeaponTypeFlag.values()) if(w.hasFlag(x)) f.append(x).append(',');
      if(e instanceof InfantryWeapon i) o.println("INF\t"+e.getInternalName()+"\t"+e.getName()+"\t"+i.getInfantryDamage()+"\t"+i.getInfantryRange()+"\t"+i.getCrew()+"\t"+i.getBursts()+"\t"+i.getShots()+"\t"+f+"\t"+e.getBV(null)+"\t"+names);
      else if(f.indexOf("F_BA_WEAPON")>=0) o.println("BAW\t"+e.getInternalName()+"\t"+e.getName()+"\t"+w.getDamage()+"\t"+w.getRackSize()+"\t"+w.getMinimumRange()+"/"+w.getShortRange()+"/"+w.getMediumRange()+"/"+w.getLongRange()+"\t"+w.getInfantryDamageClass()+"\t"+w.getAmmoType()+"\t"+f+"\t"+e.getBV(null)+"\t"+names+"\t"+w.getHeat()+"\t"+e.getClass().getSimpleName()); }
    else if(e instanceof MiscType m){ StringBuilder f=new StringBuilder(); for(MiscTypeFlag x:MiscTypeFlag.values()) if(m.hasFlag(x)) f.append(x).append(',');
      String s=f.toString(); if(s.contains("F_ARMOR_KIT")||s.contains("F_BA_EQUIPMENT")||s.contains("F_INF_EQUIPMENT")) o.println("MISC\t"+e.getInternalName()+"\t"+e.getName()+"\t"+(s.contains("F_ARMOR_KIT")?m.getDamageDivisor():0)+"\t"+s+"\t"+names); } }
  Path root=Paths.get(a[0]); List<Path> l; try(Stream<Path> s=Files.walk(root)){ l=s.filter(p->p.toString().endsWith(".blk")&&(p.toString().contains("/infantry/")||p.toString().contains("/battlearmor/"))).sorted().collect(Collectors.toList()); }
  for(Path p:l){ String n=root.relativize(p).toString(); try { Entity e=new MekFileParser(p.toFile()).getEntity();
    if(e instanceof ConvInfantry c) o.println("UNIT\t"+n+"\t"+c.getDamagePerTrooper()+"\t"+(c.getSecondaryWeaponsPerSquad()>1&&c.getSecondaryWeapon()!=null?c.getSecondaryWeapon():c.getPrimaryWeapon()).getInfantryRange()+"\t"+c.calcDamageDivisor()+"\t"+c.getWalkMP()+"\t"+c.getRunMP()+"\t"+c.getJumpMP()+"\t"+c.getOInternal(0)+"\t"+c.getWeight()+"\t"+c.canMakeAntiMekAttacks()+"\t"+c.getMovementMode()+"\t"+c.isMechanized()+"\t"+c.getAllUMUCount()+"\t"+c.getVTOLMP());
    else if(e instanceof BattleArmor c) o.println("BA\t"+n+"\t"+c.getWalkMP()+"\t"+c.getJumpMP()+"\t"+c.getOriginalWalkMP()+"\t"+c.getAllUMUCount()+"\t"+c.canMakeAntiMekAttacks()+"\t"+c.canDoMechanizedBA()+"\t"+c.getMovementMode()+"\t"+c.isBurdened()+"\t"+c.getSquadSize());
   } catch(Throwable t){ o.println("ERR\t"+n+"\t"+t); } }
  o.close(); java.lang.System.exit(0); } }
