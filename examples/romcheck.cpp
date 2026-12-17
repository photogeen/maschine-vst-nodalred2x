#include "n2xLib/n2xrom.h"
#include <fstream>
#include <iostream>
int main(int argc,char** argv){
 int result=0;
 for(int i=1;i<argc;++i){
  std::ifstream f(argv[i],std::ios::binary);
  std::vector<uint8_t> data{std::istreambuf_iterator<char>(f),{}};
  bool valid=data.size()==n2x::g_romSize && n2x::Rom::isValidRom(data);
  std::cout<<argv[i]<<" "<<data.size()<<" bytes, n2xLib: "<<(valid?"accepted":"rejected")<<std::endl;
  if(!valid)result=1;
 }
 return result;
}
